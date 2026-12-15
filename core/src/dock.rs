use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};

use crate::programs::{self, Os};
use crate::settings::Settings;

pub struct Entry {
    pub id: &'static str,
    pub label: &'static str,
    pub programs: &'static [&'static str],
    pub terminal: bool,
    pub hint: &'static str,
}

pub const ENTRIES: [Entry; 8] = [
    Entry { id: "claude-code", label: "Claude Code", programs: &["claude"], terminal: true, hint: "curl -fsSL https://claude.ai/install.sh | bash" },
    Entry { id: "codex", label: "Codex", programs: &["codex"], terminal: true, hint: "npm install -g @openai/codex" },
    Entry { id: "opencode", label: "OpenCode", programs: &["opencode"], terminal: true, hint: "curl -fsSL https://opencode.ai/install | bash" },
    Entry { id: "grok-build", label: "Grok Build", programs: &["grok"], terminal: true, hint: "curl -fsSL https://x.ai/cli/install.sh | bash" },
    Entry { id: "cursor", label: "Cursor", programs: &["cursor-agent", "cursor"], terminal: true, hint: "curl https://cursor.com/install -fsS | bash" },
    Entry { id: "antigravity", label: "Antigravity", programs: &["antigravity"], terminal: false, hint: "curl -fsSL https://antigravity.google/cli/install.sh | bash" },
    Entry { id: "ollama", label: "Ollama", programs: &["ollama"], terminal: false, hint: "https://ollama.com/download" },
    Entry { id: "providers", label: "Language model providers", programs: &[], terminal: false, hint: "" },
];

#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub id: &'static str,
    pub label: &'static str,
    pub found: bool,
    pub program: Option<PathBuf>,
    pub hint: String,
    pub how: &'static str,
}

fn install_hint(entry: &Entry) -> String {
    let key = match entry.id {
        "claude-code" => "claude",
        "grok-build" => "grok",
        other => other,
    };
    programs::install_line(key, Os::current()).map(str::to_string).unwrap_or_else(|| entry.hint.to_string())
}

fn ollama_answers(settings: &Settings) -> bool {
    let base = settings.providers.get("ollama").map(|p| p.base_url.clone()).unwrap_or_default();
    if base.is_empty() {
        return false;
    }
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(2)).build();
    agent.get(&format!("{base}/models")).call().is_ok()
}

fn locate(entry: &Entry) -> Option<PathBuf> {
    entry.programs.iter().find_map(|p| programs::find(p))
}

pub fn rows(settings: &Settings) -> Vec<Row> {
    ENTRIES
        .iter()
        .map(|e| {
            let program = locate(e);
            let (found, how) = match e.id {
                "providers" => (true, "providers"),
                "ollama" => (program.is_some() || ollama_answers(settings), "providers"),
                _ => (program.is_some(), if e.terminal { "terminal" } else { "program" }),
            };
            Row { id: e.id, label: e.label, found, program, hint: install_hint(e), how }
        })
        .collect()
}

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("."))
}

fn quiet(mut command: Command) -> Result<(), String> {
    command.current_dir(home()).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(target_os = "macos")]
fn in_terminal(exe: Option<&Path>) -> Result<(), String> {
    let single_quoted = |text: &str| format!("'{}'", text.replace('\'', "'\\''"));
    let line = match exe {
        Some(exe) => format!("cd {} && {}", single_quoted(&home().to_string_lossy()), single_quoted(&exe.to_string_lossy())),
        None => format!("cd {}", single_quoted(&home().to_string_lossy())),
    };
    let script = format!("tell application \"Terminal\" to do script \"{}\"", line.replace('\\', "\\\\").replace('"', "\\\""));
    let mut command = Command::new("osascript");
    command.args(["-e", &script, "-e", "tell application \"Terminal\" to activate"]);
    quiet(command)
}

#[cfg(windows)]
fn in_terminal(exe: Option<&Path>) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
    let mut command = match exe {
        Some(exe) => programs::start(&programs::plain_name(exe), exe, &[])?,
        None => Command::new("cmd.exe"),
    };
    command.creation_flags(CREATE_NEW_CONSOLE);
    command.current_dir(home());
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "macos", windows)))]
fn in_terminal(exe: Option<&Path>) -> Result<(), String> {
    const TERMINALS: [(&str, &[&str]); 10] = [
        ("x-terminal-emulator", &["-e"]),
        ("gnome-terminal", &["--"]),
        ("konsole", &["-e"]),
        ("xfce4-terminal", &["-x"]),
        ("kitty", &[]),
        ("alacritty", &["-e"]),
        ("foot", &[]),
        ("wezterm", &["start", "--"]),
        ("ptyxis", &["--"]),
        ("xterm", &["-e"]),
    ];
    let chosen = std::env::var("TERMINAL").ok().filter(|t| !t.trim().is_empty());
    let mut tried = Vec::new();
    let candidates: Vec<(String, Vec<&str>)> = chosen.into_iter().map(|t| (t, vec!["-e"])).chain(TERMINALS.iter().map(|(t, a)| (t.to_string(), a.to_vec()))).collect();
    for (terminal, run) in candidates {
        let Some(found) = programs::find_in(&std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default(), &terminal) else {
            tried.push(terminal);
            continue;
        };
        let mut command = Command::new(found);
        if let Some(exe) = exe {
            command.args(&run).arg(exe);
        }
        return quiet(command);
    }
    Err(format!("no terminal program was found (looked for {}); set TERMINAL to yours", tried.join(", ")))
}

pub fn start(id: &str) -> Result<Value, String> {
    if id == "terminal" {
        in_terminal(None)?;
        return Ok(json!({ "id": id, "done": "terminal" }));
    }
    let entry = ENTRIES.iter().find(|e| e.id == id).ok_or_else(|| format!("there is no agent {id:?} in the dock"))?;
    if entry.id == "providers" || entry.id == "ollama" {
        return Ok(json!({ "id": id, "done": "providers" }));
    }
    let exe = locate(entry).ok_or_else(|| format!("{} was not found on this computer. To install it: {}", entry.label, install_hint(entry)))?;
    let stem = exe.file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let terminal_program = entry.terminal && !(entry.id == "cursor" && stem == "cursor");
    if terminal_program {
        in_terminal(Some(&exe))?;
        return Ok(json!({ "id": id, "done": "terminal", "program": exe }));
    }
    quiet(programs::start(&programs::plain_name(&exe), &exe, &[])?)?;
    Ok(json!({ "id": id, "done": "program", "program": exe }))
}
