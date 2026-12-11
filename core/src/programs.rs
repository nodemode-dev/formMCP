use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

pub const SHELL_LIMIT: Duration = Duration::from_secs(3);
pub const NO_SHELL: &str = "FORMMCP_NO_SHELL_PATH";
const OPEN: &str = "__FORMMCP_PATH_OPEN__";
const CLOSE: &str = "__FORMMCP_PATH_CLOSE__";
const SHELLS: &[&str] = &["zsh", "bash", "fish", "ksh", "sh", "dash"];

const HOME_DIRS: &[&str] = &[
    ".local/bin",
    ".claude/local",
    ".claude/bin",
    ".grok/bin",
    ".npm-global/bin",
    ".npm-packages/bin",
    ".volta/bin",
    ".asdf/shims",
    ".local/share/mise/shims",
    ".nodenv/shims",
    ".bun/bin",
    ".yarn/bin",
    ".cargo/bin",
    ".nix-profile/bin",
    "bin",
];
const MACOS_HOME_DIRS: &[&str] = &["Library/pnpm", "Library/Application Support/fnm/aliases/default/bin"];
const LINUX_HOME_DIRS: &[&str] = &[".local/share/pnpm", ".local/share/fnm/aliases/default/bin", ".linuxbrew/bin"];
const MACOS_DIRS: &[&str] = &["/opt/homebrew/bin", "/usr/local/bin", "/opt/local/bin"];
const LINUX_DIRS: &[&str] = &["/usr/local/bin", "/home/linuxbrew/.linuxbrew/bin", "/snap/bin"];
const WINDOWS_HOME_DIRS: &[&str] = &[".local\\bin", ".claude\\local", ".claude\\bin", ".grok\\bin", ".bun\\bin", ".volta\\bin", ".cargo\\bin", "scoop\\shims"];
const WINDOWS_VAR_DIRS: &[(&str, &str)] = &[
    ("APPDATA", "npm"),
    ("LOCALAPPDATA", "pnpm"),
    ("LOCALAPPDATA", "Volta\\bin"),
    ("LOCALAPPDATA", "Microsoft\\WinGet\\Links"),
    ("LOCALAPPDATA", "Programs\\claude"),
    ("LOCALAPPDATA", "Programs\\grok"),
    ("ProgramFiles", "nodejs"),
    ("NVM_SYMLINK", ""),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Os {
    Linux,
    Macos,
    Windows,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(windows) {
            Os::Windows
        } else if cfg!(target_os = "macos") {
            Os::Macos
        } else {
            Os::Linux
        }
    }
}

pub fn override_var(program: &str) -> String {
    format!("FORMMCP_{}_BIN", program.to_uppercase().replace('-', "_"))
}

const INSTALL_LINES: &[(&str, &str, &str)] = &[
    ("claude", "curl -fsSL https://claude.ai/install.sh | bash", "irm https://claude.ai/install.ps1 | iex"),
    ("codex", "npm install -g @openai/codex", "npm install -g @openai/codex"),
    ("cursor", "curl https://cursor.com/install -fsS | bash", "irm 'https://cursor.com/install?win32=true' | iex"),
    ("antigravity", "curl -fsSL https://antigravity.google/cli/install.sh | bash", "irm https://antigravity.google/cli/install.ps1 | iex"),
    ("grok", "curl -fsSL https://x.ai/cli/install.sh | bash", "irm https://x.ai/cli/install.ps1 | iex"),
];

pub fn install_line(program: &str, os: Os) -> Option<&'static str> {
    INSTALL_LINES.iter().find(|(key, _, _)| *key == program).map(|(_, unix, windows)| if os == Os::Windows { *windows } else { *unix })
}

pub fn install_argv(program: &str, os: Os) -> Vec<String> {
    let Some(line) = install_line(program, os) else { return Vec::new() };
    if os == Os::Windows {
        return ["powershell.exe", "-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", line].map(String::from).to_vec();
    }
    let fallback = if os == Os::Macos { "/bin/zsh" } else { "/bin/bash" };
    let shell = std::env::var("SHELL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| fallback.to_string());
    vec![shell, "-l".into(), "-c".into(), line.to_string()]
}

fn version_key(name: &str) -> Vec<u64> {
    name.trim_start_matches('v').split('.').map(|part| part.parse().unwrap_or(0)).collect()
}

fn nvm_dirs(home: &Path) -> Vec<PathBuf> {
    let base = home.join(".nvm").join("versions").join("node");
    let Ok(entries) = std::fs::read_dir(&base) else { return Vec::new() };
    let mut versions: Vec<String> = entries.flatten().filter_map(|e| e.file_name().to_str().map(str::to_string)).collect();
    versions.sort_by(|a, b| version_key(b).cmp(&version_key(a)).then_with(|| a.cmp(b)));
    versions.into_iter().map(|v| base.join(v).join("bin")).collect()
}

pub fn known_dirs(os: Os, home: &Path, var: &dyn Fn(&str) -> Option<PathBuf>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if os == Os::Windows {
        out.extend(WINDOWS_HOME_DIRS.iter().map(|d| home.join(d)));
        for (name, rest) in WINDOWS_VAR_DIRS {
            if let Some(base) = var(name) {
                out.push(if rest.is_empty() { base } else { base.join(rest) });
            }
        }
        return out;
    }
    if let Some(prefix) = var("NPM_CONFIG_PREFIX") {
        out.push(prefix.join("bin"));
    }
    out.extend(HOME_DIRS.iter().map(|d| home.join(d)));
    out.extend(nvm_dirs(home));
    let (own, shared) = if os == Os::Macos { (MACOS_HOME_DIRS, MACOS_DIRS) } else { (LINUX_HOME_DIRS, LINUX_DIRS) };
    out.extend(own.iter().map(|d| home.join(d)));
    out.extend(shared.iter().map(PathBuf::from));
    out
}

pub fn shell_dirs(shell: &Path, limit: Duration) -> Option<Vec<PathBuf>> {
    let name = shell.file_name()?.to_str()?;
    if !SHELLS.contains(&name) {
        return None;
    }
    let script = if name == "fish" { format!("printf '%s%s%s' {OPEN} (string join : $PATH) {CLOSE}") } else { format!("printf '%s%s%s' {OPEN} \"$PATH\" {CLOSE}") };
    let mut child = Command::new(shell).args(["-l", "-i", "-c", &script]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        let mut chunk = [0u8; 4096];
        loop {
            match out.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    seen.extend_from_slice(&chunk[..n]);
                    if String::from_utf8_lossy(&seen).contains(CLOSE) {
                        break;
                    }
                }
            }
        }
        let _ = send.send(seen);
    });
    let got = receive.recv_timeout(limit);
    let _ = child.kill();
    let _ = child.wait();
    let text = String::from_utf8_lossy(&got.ok()?).to_string();
    let inner = text.split(OPEN).nth(1)?.split(CLOSE).next()?.to_string();
    let dirs: Vec<PathBuf> = std::env::split_paths(&inner).filter(|d| d.is_absolute()).collect();
    (!dirs.is_empty()).then_some(dirs)
}

fn session_shell() -> &'static [PathBuf] {
    static ASKED: OnceLock<Vec<PathBuf>> = OnceLock::new();
    ASKED.get_or_init(|| {
        if cfg!(windows) || std::env::var_os(NO_SHELL).is_some() {
            return Vec::new();
        }
        let fallback = if cfg!(target_os = "macos") { "/bin/zsh" } else { "/bin/bash" };
        let shell = std::env::var_os("SHELL").map(PathBuf::from).filter(|s| s.is_file()).unwrap_or_else(|| PathBuf::from(fallback));
        shell_dirs(&shell, SHELL_LIMIT).unwrap_or_default()
    })
}

pub fn order(first: Vec<PathBuf>, second: Vec<PathBuf>, third: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for dir in first.into_iter().chain(second).chain(third) {
        if !dir.as_os_str().is_empty() && !out.contains(&dir) {
            out.push(dir);
        }
    }
    out
}

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn process_dirs() -> Vec<PathBuf> {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default()
}

fn known() -> Vec<PathBuf> {
    known_dirs(Os::current(), &home(), &|name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from))
}

pub fn runnable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.metadata().map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0).unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

pub fn find_in(dirs: &[PathBuf], program: &str) -> Option<PathBuf> {
    let names = if cfg!(windows) { vec![format!("{program}.exe"), format!("{program}.cmd"), format!("{program}.bat")] } else { vec![program.to_string()] };
    dirs.iter().flat_map(|dir| names.iter().map(move |name| dir.join(name))).find(|candidate| runnable(candidate))
}

pub fn find_with(program: &str, chosen: Option<PathBuf>, process: &[PathBuf], known: &[PathBuf], shell: &dyn Fn() -> Vec<PathBuf>) -> Option<PathBuf> {
    chosen.filter(|path| runnable(path)).or_else(|| find_in(process, program)).or_else(|| find_in(known, program)).or_else(|| find_in(&shell(), program))
}

pub fn find(program: &str) -> Option<PathBuf> {
    let chosen = std::env::var_os(override_var(program)).filter(|v| !v.is_empty()).map(PathBuf::from);
    find_with(program, chosen, &process_dirs(), &known(), &|| session_shell().to_vec())
}

pub fn child_path(exe: &Path, shell: &[PathBuf], known: Vec<PathBuf>, process: Vec<PathBuf>) -> OsString {
    let mut first: Vec<PathBuf> = Vec::new();
    if let Some(dir) = exe.parent() {
        first.push(dir.to_path_buf());
    }
    if let Some(dir) = exe.canonicalize().ok().and_then(|real| real.parent().map(Path::to_path_buf)) {
        first.push(dir);
    }
    first.extend(shell.iter().cloned());
    let all = order(first, known.into_iter().filter(|d| d.is_dir()).collect(), process);
    std::env::join_paths(all.iter().filter(|d| !d.to_string_lossy().contains(if cfg!(windows) { ';' } else { ':' }))).unwrap_or_default()
}

pub fn command(exe: &Path) -> Command {
    let mut command = Command::new(exe);
    command.env("PATH", child_path(exe, session_shell(), known(), process_dirs()));
    command
}

const SHIM_OWN_VARS: [&str; 4] = ["dp0", "_prog", "pathext", "node_path"];
const DP0: &str = r#""%(?:~dp0|dp0%)\\?([^"%\r\n]+?\.EXT)""#;
const RUNNER: &str = r#"(?:"%_prog%"|(node|bun)(?:\.exe)?|"%(?:~dp0|dp0%)\\?(node|bun)\.exe")"#;

struct ShimWords {
    script: regex::Regex,
    exe: regex::Regex,
    sets: regex::Regex,
    prog: regex::Regex,
    prog_value: regex::Regex,
    stream: regex::Regex,
}

fn shim_words() -> &'static ShimWords {
    static WORDS: OnceLock<ShimWords> = OnceLock::new();
    WORDS.get_or_init(|| {
        let line = |middle: String| regex::Regex::new(&format!(r"(?im)(?:^|&)[ \t]*@?{middle}[ \t]+%\*[ \t\r]*$")).expect("shim pattern");
        ShimWords {
            script: line(format!(r"{RUNNER}[ \t]+{}", DP0.replace("EXT", "(?:js|cjs|mjs)"))),
            exe: line(DP0.replace("EXT", "exe")),
            sets: regex::Regex::new(r#"(?i)\bset[ \t]+"?([A-Za-z_]\w*)="#).expect("set pattern"),
            prog: regex::Regex::new(r#"(?i)\bset[ \t]+"?_prog=([^"\r\n]*)"#).expect("prog pattern"),
            prog_value: regex::Regex::new(r"(?i)^(?:%(?:~dp0|dp0%)\\?)?(node|bun)(?:\.exe)?$").expect("runner pattern"),
            stream: regex::Regex::new(r"(?i)(?:::\$data)?[ .]*$").expect("stream pattern"),
        }
    })
}

pub fn plain_name(path: &Path) -> String {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    shim_words().stream.replace(&name, "").to_lowercase()
}

pub fn batch_file(path: &Path) -> bool {
    let name = plain_name(path);
    name.ends_with(".cmd") || name.ends_with(".bat")
}

fn beside(folder: &Path, rel: &str) -> PathBuf {
    rel.replace('\\', "/").split('/').filter(|part| !part.is_empty()).fold(folder.to_path_buf(), |path, part| path.join(part))
}

pub fn shim_target(shim: &Path) -> Option<Vec<PathBuf>> {
    let words = shim_words();
    let folder = shim.parent()?;
    let bytes = std::fs::read(shim).ok()?;
    let text = String::from_utf8_lossy(&bytes[..bytes.len().min(65536)]).into_owned();
    if words.sets.captures_iter(&text).any(|c| !SHIM_OWN_VARS.contains(&c[1].to_lowercase().as_str())) {
        return None;
    }
    let lines: Vec<regex::Captures> = words.script.captures_iter(&text).collect();
    let scripts: Vec<PathBuf> = lines.iter().map(|c| beside(folder, &c[3])).collect();
    let exes: Vec<PathBuf> = words.exe.captures_iter(&text).map(|c| beside(folder, &c[1])).collect();
    let one = |list: &[PathBuf]| list.iter().all(|p| *p == list[0]);
    if !scripts.is_empty() && exes.is_empty() && one(&scripts) && scripts[0].is_file() {
        let named: Vec<String> = lines.iter().map(|c| c.get(1).or_else(|| c.get(2)).map(|m| m.as_str().to_lowercase()).unwrap_or_default()).collect();
        let mut stems: Vec<String> = named.iter().filter(|n| !n.is_empty()).cloned().collect();
        if named.iter().any(String::is_empty) {
            for value in words.prog.captures_iter(&text) {
                stems.push(words.prog_value.captures(value[1].trim())?[1].to_lowercase());
            }
        }
        stems.sort();
        stems.dedup();
        let [runner] = stems.as_slice() else { return None };
        let near = folder.join(format!("{runner}.exe"));
        let found = if near.is_file() { Some(near) } else { find_in(&process_dirs(), runner) };
        return found.map(|exe| vec![exe, scripts[0].clone()]);
    }
    if !exes.is_empty() && scripts.is_empty() && one(&exes) && !["node.exe", "bun.exe"].contains(&plain_name(&exes[0]).as_str()) && exes[0].is_file() {
        return Some(vec![exes[0].clone()]);
    }
    None
}

fn needs_quotes(word: &str) -> bool {
    word.contains([' ', '\t'])
}

pub fn cmd_safe(words: &[String], program: &str) -> Result<(), String> {
    let refusal = format!("Windows starts this program through the command interpreter (cmd.exe), which would change or act on the text, so it was not started. Set {} to the program's .exe so it starts without the command interpreter", override_var(program));
    for (index, word) in words.iter().enumerate() {
        if word.chars().any(|c| "&|<>^()!%\"".contains(c) || c.is_control()) {
            let what = if index == 0 { "The path of this program" } else { "A word for this program" };
            return Err(format!("{what} has one of & | < > ^ ( ) ! % \" or a control character. {refusal}"));
        }
    }
    let (first, rest) = words.split_first().ok_or("there is no program to start")?;
    if needs_quotes(first) && (first.contains('@') || rest.iter().any(|w| w.is_empty() || needs_quotes(w))) {
        return Err(format!("The path of this program has a space, and the command interpreter would drop its quotes when an @ is in it or another word has a space or is empty. {refusal}"));
    }
    Ok(())
}

#[cfg(windows)]
pub fn short_name(path: &str) -> String {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    #[link(name = "kernel32")]
    extern "system" {
        fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
    }
    if !Path::new(path).exists() {
        return path.to_string();
    }
    let wide: Vec<u16> = std::ffi::OsStr::new(path).encode_wide().chain(Some(0)).collect();
    let size = unsafe { GetShortPathNameW(wide.as_ptr(), std::ptr::null_mut(), 0) };
    if size == 0 {
        return path.to_string();
    }
    let mut buffer = vec![0u16; size as usize];
    let written = unsafe { GetShortPathNameW(wide.as_ptr(), buffer.as_mut_ptr(), size) } as usize;
    if written == 0 || written >= buffer.len() {
        return path.to_string();
    }
    let short = OsString::from_wide(&buffer[..written]).to_string_lossy().into_owned();
    if short.is_empty() || needs_quotes(&short) { path.to_string() } else { short }
}

#[cfg(not(windows))]
pub fn short_name(path: &str) -> String {
    path.to_string()
}

pub fn start(program: &str, exe: &Path, args: &[String]) -> Result<Command, String> {
    if !cfg!(windows) || !batch_file(exe) {
        let mut started = command(exe);
        started.args(args);
        return Ok(started);
    }
    if let Some(direct) = shim_target(exe).filter(|d| !batch_file(&d[0])) {
        let mut started = command(&direct[0]);
        started.args(&direct[1..]).args(args);
        return Ok(started);
    }
    let mut words: Vec<String> = std::iter::once(exe.to_string_lossy().into_owned()).chain(args.iter().cloned()).collect();
    if let Err(refused) = cmd_safe(&words, program) {
        let shorter: Vec<String> = words.iter().map(|w| if needs_quotes(w) { short_name(w) } else { w.clone() }).collect();
        if shorter == words {
            return Err(refused);
        }
        cmd_safe(&shorter, program)?;
        words = shorter;
    }
    let mut started = command(Path::new(&words[0]));
    started.args(&words[1..]);
    Ok(started)
}
