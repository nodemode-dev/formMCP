use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use formmcp_core::clients::{self, Client, Launcher, Link};
use formmcp_core::mounts::{Mount, Volume};

static ENV: Mutex<()> = Mutex::new(());

struct Scratch {
    dir: PathBuf,
    _guard: MutexGuard<'static, ()>,
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn scratch(name: &str) -> Scratch {
    let guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("formmcp-host-files-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".codex")).unwrap();
    fs::create_dir_all(dir.join(".cursor")).unwrap();
    std::env::set_var("HOME", &dir);
    std::env::set_var("USERPROFILE", &dir);
    std::env::set_var("CODEX_HOME", dir.join(".codex"));
    for key in ["FORMMCP_DEV_ROOTS", "FORMPORTAL_ROOT", "FORMPORTAL_BIN", "FORMMCP_CATALOG", "FORMAI_CATALOG_PUBKEY", "FORMMCP_LAUNCHER"] {
        std::env::remove_var(key);
    }
    fs::create_dir_all(dir.join("FormMCP")).unwrap();
    fs::write(dir.join("FormMCP").join("formmcp"), "stand-in").unwrap();
    Scratch { dir, _guard: guard }
}

fn program() -> String {
    PathBuf::from(std::env::var_os("HOME").expect("a scratch home")).join("FormMCP").join("formmcp").to_string_lossy().into_owned()
}

fn launcher() -> Launcher {
    Launcher { program: PathBuf::from(program()), args: vec!["mcp".to_string()] }
}

fn config(scratch: &Scratch, client: Client) -> PathBuf {
    let path = clients::state(client).config.expect("a config path");
    assert!(path.starts_with(&scratch.dir), "{} is outside the scratch dir", path.display());
    path
}

fn connect(client: Client, on: bool) -> Result<Link, String> {
    let mut out = clients::connect(&[client], &launcher(), on);
    out.remove(0).map(|s| s.state).map_err(|(_, e)| e)
}

fn files(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

fn parses(text: &str) -> toml_edit::DocumentMut {
    text.parse::<toml_edit::DocumentMut>().unwrap_or_else(|e| panic!("not valid TOML ({}):\n{text}", e.message()))
}

#[test]
fn codex_header_text_inside_a_multi_line_string_is_not_a_section() {
    for quote in ["\"\"\"", "'''"] {
        let scratch = scratch(if quote.starts_with('"') { "codex-basic" } else { "codex-literal" });
        let path = config(&scratch, Client::Codex);
        let original = format!("[profiles.a]\nnote = {quote}\n[mcp_servers.formmcp]\ncommand = \"/x/formmcp\"\n{quote}\n");
        fs::write(&path, &original).unwrap();
        parses(&original);

        assert_eq!(clients::state(Client::Codex).state, Link::NotConnected, "a header inside {quote} read as a section");
        assert_eq!(connect(Client::Codex, true), Ok(Link::Connected));

        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(&original), "the string was changed:\n{text}");
        let doc = parses(&text);
        assert_eq!(doc["profiles"]["a"]["note"].as_str(), Some("[mcp_servers.formmcp]\ncommand = \"/x/formmcp\"\n"));
        assert_eq!(doc["mcp_servers"]["formmcp"]["command"].as_str(), Some(program().as_str()));

        assert_eq!(connect(Client::Codex, false), Ok(Link::NotConnected));
        assert_eq!(fs::read_to_string(&path).unwrap().trim_end(), original.trim_end());
    }
}

#[test]
fn codex_section_holding_a_multi_line_string_is_replaced_whole() {
    let scratch = scratch("codex-own-string");
    let path = config(&scratch, Client::Codex);
    let original = "[mcp_servers.formmcp]\ncommand = \"/old/formmcp\"\nnote = \"\"\"\n[profiles.b]\nx = 1\n\"\"\"\n\n# context7\n[mcp_servers.context7]\ncommand = \"npx\"\n";
    fs::write(&path, original).unwrap();

    assert_eq!(clients::state(Client::Codex).state, Link::Missing);
    assert_eq!(connect(Client::Codex, true), Ok(Link::Connected));

    let text = fs::read_to_string(&path).unwrap();
    let doc = parses(&text);
    assert_eq!(doc["mcp_servers"]["formmcp"]["command"].as_str(), Some(program().as_str()));
    assert!(doc.get("profiles").is_none(), "text from the old string was left behind:\n{text}");
    assert!(text.ends_with("\n# context7\n[mcp_servers.context7]\ncommand = \"npx\"\n"), "the next section changed:\n{text}");
}

#[test]
fn codex_config_that_does_not_parse_is_refused_and_left_alone() {
    let scratch = scratch("codex-invalid");
    let path = config(&scratch, Client::Codex);
    let original = "[mcp_servers.other\ncommand = \"npx\"\n";
    fs::write(&path, original).unwrap();
    let before = files(path.parent().unwrap());

    let err = connect(Client::Codex, true).expect_err("an unparseable config.toml was accepted");
    assert!(err.contains("not valid TOML") && err.contains("not changed"), "message: {err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    assert_eq!(files(path.parent().unwrap()), before, "a file was added beside config.toml");

    let state = clients::state(Client::Codex);
    assert_eq!(state.state, Link::NotConnected);
    assert!(state.note.as_deref().is_some_and(|n| n.contains("not valid TOML")), "note: {:?}", state.note);
}

const CURSOR_OTHER: &str = "    \"zeta\": {\n      \"command\": \"npx\",\n      \"args\": [\"-y\", \"caf\\u00e9\"],\n      \"timeout\": 1.50\n    },\n    \"alpha\": {\"command\": \"uvx\"}";

#[test]
fn cursor_connect_and_remove_keep_every_other_byte() {
    let scratch = scratch("cursor-bytes");
    let path = config(&scratch, Client::Cursor);
    let original = format!("{{\n    \"theme\": \"dark\",\n    \"mcpServers\": {{\n{CURSOR_OTHER}\n    }},\n    \"aaa\": 2.50\n}}\n");
    fs::write(&path, &original).unwrap();

    assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected));
    let text = fs::read_to_string(&path).unwrap();
    let head = format!("{{\n    \"theme\": \"dark\",\n    \"mcpServers\": {{\n{CURSOR_OTHER},\n    \"formmcp\": ");
    assert!(text.starts_with(&head), "the text before the new entry changed:\n{text}");
    assert!(text.ends_with("\n    },\n    \"aaa\": 2.50\n}\n"), "the text after the new entry changed:\n{text}");
    let data: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["mcpServers"]["formmcp"]["command"], program());

    assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected));
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "a second Connect changed the file");

    assert_eq!(connect(Client::Cursor, false), Ok(Link::NotConnected));
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn cursor_reconnect_replaces_only_the_formmcp_value() {
    let scratch = scratch("cursor-replace");
    let path = config(&scratch, Client::Cursor);
    let head = format!("{{\n\t\"mcpServers\": {{\n{},\n\t\t\"formmcp\": ", CURSOR_OTHER.replace("    ", "\t"));
    let tail = ",\n\t\t\"last\": {\"command\": \"z\"}\n\t}\n}";
    fs::write(&path, format!("{head}{{\"command\": \"/old/formmcp\", \"args\": []}}{tail}")).unwrap();

    assert_eq!(clients::state(Client::Cursor).state, Link::Missing);
    assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected));

    let text = fs::read_to_string(&path).unwrap();
    assert!(text.starts_with(&head) && text.ends_with(tail), "text outside the formmcp value changed:\n{text}");
    let data: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["mcpServers"]["formmcp"]["command"], program());
}

#[test]
fn cursor_file_with_comments_is_refused_with_the_reason() {
    let scratch = scratch("cursor-comments");
    let path = config(&scratch, Client::Cursor);
    let original = "{\n  // mine\n  \"mcpServers\": {}\n}\n";
    fs::write(&path, original).unwrap();

    let state = clients::state(Client::Cursor);
    assert!(state.note.as_deref().is_some_and(|n| n.contains("comments")), "note: {:?}", state.note);

    let err = connect(Client::Cursor, true).expect_err("a file with comments was accepted");
    assert!(err.contains("comments") && err.contains("not changed"), "message: {err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn cursor_compact_crlf_and_byte_order_mark_files_round_trip() {
    let shapes = [
        "{\"mcpServers\":{\"a\":{\"command\":\"x\",\"n\":1.50}},\"z\":[1,2]}",
        "{\r\n  \"mcpServers\": {\r\n    \"a\": {\r\n      \"command\": \"x\"\r\n    }\r\n  }\r\n}\r\n",
        "\u{feff}{\n  \"mcpServers\": {\n    \"a\": {\"command\": \"x\"}\n  }\n}\n",
        "{\"mcpServers\": {}, \"b\": \"\\u00e9\"}",
    ];
    for (n, original) in shapes.iter().enumerate() {
        let scratch = scratch(&format!("cursor-shape-{n}"));
        let path = config(&scratch, Client::Cursor);
        fs::write(&path, original).unwrap();

        assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected), "shape {n}");
        let text = fs::read_to_string(&path).unwrap();
        let mut data: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_else(|e| panic!("shape {n}: {e}\n{text}"));
        assert_eq!(data["mcpServers"]["formmcp"]["command"], program(), "shape {n}");
        assert!(!original.contains("\r\n") || !text.replace("\r\n", "").contains('\n'), "shape {n} mixed line endings:\n{text:?}");
        data["mcpServers"].as_object_mut().unwrap().remove("formmcp");
        let before: serde_json::Value = serde_json::from_str(original.trim_start_matches('\u{feff}')).unwrap();
        assert_eq!(data, before, "shape {n}: other settings changed");

        assert_eq!(connect(Client::Cursor, false), Ok(Link::NotConnected), "shape {n}");
        assert_eq!(&fs::read_to_string(&path).unwrap(), original, "shape {n} did not round trip");
    }
}

#[test]
fn cursor_remove_gives_back_a_file_that_had_no_mcp_servers() {
    let shapes = [
        "{\n  \"theme\": \"dark\",\n  \"aaa\": 2.50\n}\n",
        "{\"theme\":\"dark\"}",
        "{\r\n\t\"theme\": \"dark\"\r\n}\r\n",
        "\u{feff}{\n    \"theme\": \"dark\"\n}\n",
        "{}\n",
    ];
    for (n, original) in shapes.iter().enumerate() {
        let scratch = scratch(&format!("cursor-no-servers-{n}"));
        let path = config(&scratch, Client::Cursor);
        fs::write(&path, original).unwrap();

        assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected), "shape {n}");
        let text = fs::read_to_string(&path).unwrap();
        let data: serde_json::Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or_else(|e| panic!("shape {n}: {e}\n{text}"));
        assert_eq!(data["mcpServers"]["formmcp"]["command"], program(), "shape {n}");

        assert_eq!(connect(Client::Cursor, false), Ok(Link::NotConnected), "shape {n}");
        assert_eq!(fs::read_to_string(&path).unwrap().as_bytes(), original.as_bytes(), "shape {n} did not round trip");
    }
}

#[test]
fn cursor_remove_keeps_an_mcp_servers_object_the_person_wrote() {
    let scratch = scratch("cursor-own-empty");
    let path = config(&scratch, Client::Cursor);
    let original = "{\n  \"mcpServers\": {\n  },\n  \"theme\": \"dark\"\n}\n";
    fs::write(&path, original).unwrap();
    assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected));
    assert_eq!(connect(Client::Cursor, false), Ok(Link::NotConnected));
    let text = fs::read_to_string(&path).unwrap();
    let data: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data, serde_json::json!({"mcpServers": {}, "theme": "dark"}), "{text}");
}

#[test]
fn antigravity_is_the_fourth_client_and_its_file_is_under_gemini_config() {
    let scratch = scratch("antigravity-fresh");
    assert_eq!(clients::CLIENTS.map(Client::label), ["Claude Code", "Codex", "Cursor", "Antigravity", "Grok Build"]);
    assert_eq!(Client::parse("Antigravity"), Some(Client::Antigravity));
    assert_eq!(Client::parse("agy"), Some(Client::Antigravity));
    let path = config(&scratch, Client::Antigravity);
    assert_eq!(path, scratch.dir.join(".gemini").join("config").join("mcp_config.json"));
    assert_eq!(clients::state(Client::Antigravity).state, Link::NotConnected);
    assert!(!path.exists());

    assert_eq!(connect(Client::Antigravity, true), Ok(Link::Connected));
    let data: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(data, serde_json::json!({"mcpServers": {"formmcp": {"command": program(), "args": ["mcp"]}}}));
}

#[test]
fn antigravity_connect_and_remove_keep_every_other_byte() {
    let scratch = scratch("antigravity-bytes");
    let path = config(&scratch, Client::Antigravity);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = "{\n  \"theme\": \"dark\",\n  \"mcpServers\": {\n    \"other\": { \"serverUrl\": \"https://example.test/mcp\", \"headers\": { \"X\": \"1\" }, \"disabled\": true },\n    \"tool\": { \"command\": \"/bin/tool\", \"args\": [\"a\"], \"timeoutSeconds\": 30 }\n  },\n  \"last\": [1, 2]\n}\n";
    fs::write(&path, original).unwrap();

    assert_eq!(connect(Client::Antigravity, true), Ok(Link::Connected));
    let text = fs::read_to_string(&path).unwrap();
    let data: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(data["mcpServers"]["formmcp"], serde_json::json!({"command": program(), "args": ["mcp"]}));
    assert_eq!(data["mcpServers"]["other"]["disabled"], true);
    assert_eq!(data["mcpServers"]["tool"]["timeoutSeconds"], 30);
    assert_eq!(data["last"], serde_json::json!([1, 2]));

    let kept = files(path.parent().unwrap());
    assert_eq!(connect(Client::Antigravity, true), Ok(Link::Connected));
    assert_eq!(fs::read_to_string(&path).unwrap(), text, "a second connect changed the file");
    assert_eq!(files(path.parent().unwrap()), kept, "a second connect wrote a file");

    assert_eq!(connect(Client::Antigravity, false), Ok(Link::NotConnected));
    assert_eq!(fs::read_to_string(&path).unwrap().as_bytes(), original.as_bytes());
}

#[test]
fn antigravity_entry_somebody_else_wrote_is_left_alone() {
    let scratch = scratch("antigravity-taken");
    let path = config(&scratch, Client::Antigravity);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let original = "{ \"mcpServers\": { \"formmcp\": { \"command\": \"/somebody/else\", \"args\": [] } } }\n";
    fs::write(&path, original).unwrap();

    let state = clients::state(Client::Antigravity);
    assert_eq!(state.state, Link::Taken);
    assert!(state.note.as_deref().is_some_and(|n| n.contains("left alone")), "note: {:?}", state.note);
    assert_eq!(connect(Client::Antigravity, true), Ok(Link::Taken));
    assert_eq!(connect(Client::Antigravity, false), Ok(Link::Taken));
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    assert_eq!(files(path.parent().unwrap()), ["mcp_config.json"]);
}

#[test]
fn antigravity_older_file_is_reported_and_left_alone() {
    let scratch = scratch("antigravity-older");
    let path = config(&scratch, Client::Antigravity);
    let older = scratch.dir.join(".gemini").join("antigravity-cli").join("mcp_config.json");
    fs::create_dir_all(older.parent().unwrap()).unwrap();
    let original = "{ \"mcpServers\": { \"old\": { \"command\": \"/x\" } } }\n";
    fs::write(&older, original).unwrap();

    let before = clients::state(Client::Antigravity);
    assert_eq!(before.state, Link::NotConnected);
    assert!(before.note.as_deref().is_some_and(|n| n.contains("older") && n.contains("left alone")), "note: {:?}", before.note);

    let done = clients::connect(&[Client::Antigravity], &launcher(), true).remove(0).expect("connect failed");
    assert_eq!(done.state, Link::Connected);
    assert!(done.note.as_deref().is_some_and(|n| n.contains(&older.display().to_string())), "note: {:?}", done.note);
    assert!(path.is_file());
    assert_eq!(fs::read_to_string(&older).unwrap(), original);
    assert_eq!(clients::state(Client::Antigravity).note, None);
}

#[test]
fn the_launcher_never_names_a_temporary_copy_of_the_app() {
    let moved = Launcher::for_exe(PathBuf::from("/private/var/folders/ab/T/AppTranslocation/0A1B/d/FormMCP.app/Contents/MacOS/formmcp"), None);
    assert!(moved.as_ref().is_err_and(|e| e.contains("Applications")), "{:?}", moved.map(|l| l.program));

    let inside = PathBuf::from("/tmp/.mount_FormMCa1b2/usr/bin/formmcp");
    let image = PathBuf::from("/opt/apps/FormMCP.AppImage");
    let from_image = Launcher::for_exe(inside.clone(), Some(image.clone())).expect("the AppImage itself is named");
    assert_eq!(from_image.program, image);
    assert_eq!(from_image.args, vec!["mcp".to_string()]);
    assert!(Launcher::for_exe(inside, None).is_err());

    let installed = PathBuf::from("/Applications/FormMCP.app/Contents/MacOS/formmcp");
    assert_eq!(Launcher::for_exe(installed.clone(), None).map(|l| l.program), Ok(installed));
}

#[test]
fn an_entry_whose_program_is_gone_shows_not_found_with_the_path() {
    let scratch = scratch("program-gone");
    let gone = scratch.dir.join("Ejected").join("formmcp").to_string_lossy().into_owned();
    let cursor = config(&scratch, Client::Cursor);
    fs::write(&cursor, serde_json::json!({"mcpServers": {"formmcp": {"command": gone, "args": ["mcp"]}}}).to_string()).unwrap();
    let codex = config(&scratch, Client::Codex);
    fs::write(&codex, format!("[mcp_servers.formmcp]\ncommand = '{gone}'\nargs = [\"mcp\"]\n")).unwrap();

    for client in [Client::Cursor, Client::Codex] {
        let state = clients::state(client);
        assert_eq!(state.state, Link::Missing, "{client:?}");
        assert_eq!(state.program.as_deref(), Some(gone.as_str()), "{client:?}");
        assert!(state.note.as_deref().is_some_and(|n| n.contains(&gone)), "{client:?} note: {:?}", state.note);
        assert_eq!(serde_json::to_value(&state).unwrap()["state"], "missing");
    }

    assert_eq!(connect(Client::Cursor, true), Ok(Link::Connected));
    let data: serde_json::Value = serde_json::from_str(&fs::read_to_string(&cursor).unwrap()).unwrap();
    assert_eq!(data["mcpServers"]["formmcp"]["command"], program());
    let connected = clients::state(Client::Cursor);
    assert_eq!((connected.program, connected.note), (Some(program()), None));

    assert_eq!(connect(Client::Codex, false), Ok(Link::NotConnected));
    assert!(parses(&fs::read_to_string(&codex).unwrap()).get("mcp_servers").is_none());
}

#[test]
fn an_entry_somebody_else_wrote_names_no_program() {
    let scratch = scratch("program-taken");
    let path = config(&scratch, Client::Cursor);
    fs::write(&path, "{\"mcpServers\": {\"formmcp\": {\"command\": \"/somebody/else\"}}}").unwrap();
    let state = clients::state(Client::Cursor);
    assert_eq!((state.state, state.program), (Link::Taken, None));
}

fn mount(point: &str, fstype: &str, read_only: bool, quarantined: bool) -> Mount {
    Mount { point: point.to_string(), fstype: fstype.to_string(), read_only, quarantined }
}

#[test]
fn a_volume_is_told_apart_from_a_disk_image_by_its_mount() {
    assert_eq!(mount("/", "apfs", true, false).volume(), Volume::Startup);
    assert_eq!(mount("/Volumes/FormMCP", "hfs", true, false).volume(), Volume::DiskImage);
    assert_eq!(mount("/Volumes/FormMCP", "apfs", false, true).volume(), Volume::DiskImage);
    assert_eq!(mount("/Volumes/Work", "apfs", false, false).volume(), Volume::External);
    assert_eq!(mount("/Volumes/Stick", "exfat", false, false).volume(), Volume::External);
    assert_eq!(mount("/Volumes/Old Drive", "ntfs", true, false).volume(), Volume::External);
}

#[test]
fn the_launcher_refuses_a_disk_image_and_takes_an_external_drive() {
    let exe = PathBuf::from("/Volumes/FormMCP/FormMCP.app/Contents/MacOS/formmcp");
    let image = Launcher::for_exe_on(exe.clone(), None, Some(&mount("/Volumes/FormMCP", "hfs", true, true)), true);
    assert!(image.as_ref().is_err_and(|e| e.contains("disk image") && e.contains("install") && e.contains("Applications")), "{:?}", image.map(|l| l.program));

    let drive = PathBuf::from("/Volumes/Work/FormMCP.app/Contents/MacOS/formmcp");
    let external = Launcher::for_exe_on(drive.clone(), None, Some(&mount("/Volumes/Work", "apfs", false, false)), true);
    assert_eq!(external.map(|l| l.program), Ok(drive.clone()));
    assert_eq!(Launcher::for_exe_on(drive.clone(), None, None, true).map(|l| l.program), Ok(drive));
}

#[test]
fn an_agent_can_still_be_disconnected_while_running_from_a_disk_image() {
    let exe = PathBuf::from("/Volumes/FormMCP/FormMCP.app/Contents/MacOS/formmcp");
    let image = mount("/Volumes/FormMCP", "hfs", true, true);
    assert_eq!(Launcher::for_exe_on(exe.clone(), None, Some(&image), false).map(|l| l.program), Ok(exe));
}

#[cfg(target_os = "macos")]
#[test]
fn the_startup_disk_reads_as_neither_an_image_nor_a_drive() {
    let root = formmcp_core::mounts::mount_of(std::path::Path::new("/")).expect("statfs answers for /");
    assert_eq!(root.point, "/");
    assert_eq!(root.volume(), Volume::Startup);
}
