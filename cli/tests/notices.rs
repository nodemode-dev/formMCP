use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

const PYTHON: &str = if cfg!(windows) { "python" } else { "python3" };
const BIN: &str = env!("CARGO_BIN_EXE_formmcp-cli");
const NOTICES: &str = "THIRD-PARTY-NOTICES.txt";
const CHECKED: [&str; 10] = [
    "setup/notices.py",
    "setup/notices_crates.py",
    "Cargo.lock",
    "frontend/package-lock.json",
    "frontend/src/ext/host-bridge.ts",
    "frontend/src/ext/LICENSE-APACHE",
    "demo/CREDITS.md",
    "demos/connect/CREDITS.md",
    "demos/safety/CREDITS.md",
    "src-tauri/tauri.conf.json",
];

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn scratch(tag: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let root = std::env::temp_dir().join(format!("formmcp-test-{}-{tag}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("home")).unwrap();
    root
}

fn check(root: &Path) -> Output {
    Command::new(PYTHON)
        .arg("-I")
        .arg(root.join("setup").join("notices.py"))
        .arg("--check")
        .env("HOME", root.join("home"))
        .env("PYTHON_KEYRING_BACKEND", "keyring.backends.fail.Keyring")
        .output()
        .expect("python3 runs")
}

fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string() + &String::from_utf8_lossy(&output.stderr)
}

fn copy_of_the_checked_files(tag: &str) -> PathBuf {
    let root = scratch(tag);
    for file in CHECKED.iter().chain([&NOTICES]) {
        let to = root.join(file);
        std::fs::create_dir_all(to.parent().unwrap()).unwrap();
        std::fs::copy(repo().join(file), to).unwrap();
    }
    root
}

fn first_crate(text: &str) -> (String, String) {
    let line = text.lines().find(|l| l.starts_with("crate: ")).expect("the notices list crates");
    let mut words = line.trim_start_matches("crate: ").split(' ');
    (words.next().unwrap().to_string(), words.next().unwrap().to_string())
}

#[test]
fn the_committed_notices_cover_what_ships() {
    let root = repo();
    let before = std::fs::read(root.join(NOTICES)).unwrap();
    let out = check(&root);
    assert!(out.status.success(), "{}", said(&out));
    assert!(said(&out).contains("cover everything that ships"), "{}", said(&out));
    assert_eq!(std::fs::read(root.join(NOTICES)).unwrap(), before, "--check writes nothing");
}

#[test]
fn the_notices_carry_full_texts_for_the_main_licences() {
    let text = std::fs::read_to_string(repo().join(NOTICES)).unwrap();
    for needle in ["Permission is hereby granted, free of charge", "TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION", "Mozilla Public License Version 2.0", "THE SOFTWARE IS PROVIDED \"AS IS\""] {
        assert!(text.contains(needle), "the notices lack {needle:?}");
    }
    for header in ["crate: tauri ", "crate: ureq ", "crate: keyring ", "npm: vite ", "source: form-extension-contract-kit ", "media: demo ", "system: webkitgtk-gtk-glib "] {
        assert!(text.contains(&format!("\n{header}")), "the notices have no section {header:?}");
    }
}

#[test]
fn a_crate_without_a_notice_fails_the_check_by_name() {
    let root = copy_of_the_checked_files("crate");
    let text = std::fs::read_to_string(root.join(NOTICES)).unwrap();
    let (name, version) = first_crate(&text);
    std::fs::write(root.join(NOTICES), text.replacen(&format!("\ncrate: {name} {version}\n"), "\ncrate gone\n", 1)).unwrap();
    let out = check(&root);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(said(&out).contains(&format!("crate {name} {version} ships but has no notice")), "{}", said(&out));
}

#[test]
fn changed_demo_credits_and_a_missing_resource_fail_the_check() {
    let root = copy_of_the_checked_files("media");
    let credits = root.join("demos/safety/CREDITS.md");
    let mut text = std::fs::read_to_string(&credits).unwrap();
    text.push_str("\nOne more credited file.\n");
    std::fs::write(&credits, text).unwrap();
    let conf = root.join("src-tauri/tauri.conf.json");
    let without = std::fs::read_to_string(&conf).unwrap().replace(", \"../THIRD-PARTY-NOTICES.txt\": \"THIRD-PARTY-NOTICES.txt\"", "");
    std::fs::write(&conf, without).unwrap();
    let out = check(&root);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(said(&out).contains("media demos/safety"), "{}", said(&out));
    assert!(said(&out).contains("does not bundle THIRD-PARTY-NOTICES.txt"), "{}", said(&out));
}

#[test]
fn a_missing_notices_file_fails_the_check() {
    let root = copy_of_the_checked_files("missing");
    std::fs::remove_file(root.join(NOTICES)).unwrap();
    let out = check(&root);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(said(&out).contains("THIRD-PARTY-NOTICES.txt is missing"), "{}", said(&out));
}

#[test]
fn the_command_line_prints_the_notices() {
    let root = scratch("cli");
    let out = Command::new(BIN).arg("notices").env_clear().env("HOME", root.join("home")).env("FORMMCP_HOME", root.join("formmcp")).output().unwrap();
    assert!(out.status.success(), "{}", said(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout), std::fs::read_to_string(repo().join(NOTICES)).unwrap());
}

#[test]
fn crates_without_a_published_licence_file_carry_the_kept_texts() {
    let text = std::fs::read_to_string(repo().join(NOTICES)).unwrap();
    assert!(!text.contains("its SPDX licence and repository are given above"), "a crate is still listed without its licence text");
    let objc2 = text.split("\ncrate: objc2 0.6.5\n").nth(1).expect("objc2 is listed").split("\n\n").next().unwrap();
    assert!(objc2.contains("the texts below are the upstream files from https://github.com/madsmtm/objc2"), "{objc2}");
    assert!(objc2.contains("[[ file LICENSE-MIT.txt") || objc2.contains("[[ begin file LICENSE-MIT.txt"), "{objc2}");
    let selectors = text.split("\ncrate: selectors 0.38.0\n").nth(1).expect("selectors is listed").split("\n\n").next().unwrap();
    assert!(selectors.contains("reconstructed from the SPDX standard text"), "{selectors}");
}

#[test]
fn a_kept_licence_text_for_a_crate_that_no_longer_ships_fails_the_check() {
    let root = copy_of_the_checked_files("kept");
    let kept = root.join("setup/licence_texts");
    std::fs::create_dir_all(kept.join("gone-crate-1.0.0")).unwrap();
    std::fs::write(kept.join("gone-crate-1.0.0/LICENSE"), "MIT text\n").unwrap();
    let index = r#"{"crates": [{"name": "gone-crate", "version": "1.0.0", "folder": "gone-crate-1.0.0", "files": ["LICENSE"],
        "source": {"kind": "upstream", "repository": "https://example.invalid/gone", "ref": "abc", "urls": []}}]}"#;
    std::fs::write(kept.join("INDEX.json"), index).unwrap();
    let out = check(&root);
    assert_eq!(out.status.code(), Some(1), "{}", said(&out));
    assert!(said(&out).contains("setup/licence_texts/gone-crate-1.0.0 is kept but the crate no longer ships"), "{}", said(&out));
}
