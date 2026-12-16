mod support;

use serde_json::{json, Value};
use support::*;

fn ids(listing: &Value) -> Vec<String> {
    listing["apps"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap().to_string()).collect()
}

fn app<'a>(listing: &'a Value, id: &str) -> &'a Value {
    listing["apps"].as_array().unwrap().iter().find(|a| a["id"] == id).unwrap_or_else(|| panic!("{id} is not listed"))
}

#[test]
fn with_no_catalogue_the_bundled_family_is_listed_with_its_flags() {
    let s = Sandbox::new("bundled");
    let listing = s.json(&["apps"], &[]);
    let bundled = bundled();
    let expected: Vec<String> = bundled["apps"].as_array().unwrap().iter().map(|a| a["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(listing["count"], json!(expected.len()));
    assert_eq!(ids(&listing), expected);
    assert!(!expected.is_empty());
    for want in bundled["apps"].as_array().unwrap() {
        let got = app(&listing, want["id"].as_str().unwrap());
        assert_eq!(got["mcp"], want["mcp"], "{}", want["id"]);
    }
    assert!(ids(&listing).contains(&"formmcp".to_string()), "formMCP lists itself (0.17.0)");
    let mcp_only = s.json(&["apps", "--mcp-only"], &[]);
    assert_eq!(mcp_only["count"], json!(bundled["apps"].as_array().unwrap().iter().filter(|a| a["mcp"] == json!(true)).count()));
    assert!(listing["source"].as_str().unwrap().contains("catalogue was not used"));
}

#[test]
fn a_signed_catalogue_updates_the_family_and_formmcp_itself() {
    let s = Sandbox::new("signed");
    let k = key(21);
    let body = catalogue(&[product("formvis", false, Some("9.8.7")), product("formnew", true, None), product("formmcp", true, Some("1.0.0"))]);
    let path = write_catalogue(&s.root, &body, Some(&k));
    let env = [("FORMMCP_CATALOG", path.to_str().unwrap()), ("FORMAI_CATALOG_PUBKEY", &public(&k))];
    let listing = s.json(&["apps"], &env);
    assert!(listing["source"].as_str().unwrap().contains("signed"), "{}", listing["source"]);
    let formvis = app(&listing, "formvis");
    assert_eq!(formvis["version"], "9.8.7");
    assert_eq!(formvis["mcp"], json!(false), "the catalogue's agents.mcp wins over the bundled flag");
    assert_eq!(app(&listing, "formnew")["mcp"], json!(true));
    assert_eq!(app(&listing, "formmcp")["version"], "1.0.0", "formMCP lists itself (0.17.0), from the catalogue like any app");
    let mut sorted = ids(&listing);
    sorted.sort();
    assert_eq!(ids(&listing), sorted);
}

#[test]
fn a_signed_catalogue_can_mark_a_bundled_app_unreleased() {
    let s = Sandbox::new("unreleased");
    let k = key(25);
    let bundled_listing = s.json(&["apps"], &[]);
    assert_eq!(app(&bundled_listing, "formpdf")["released"], json!(true));
    assert_eq!(app(&bundled_listing, "formwav")["released"], json!(true));
    let body = catalogue(&[product("formpdf", true, None), product("formvis", true, Some("2.0.0"))]);
    let path = write_catalogue(&s.root, &body, Some(&k));
    let listing = s.json(&["apps"], &[("FORMMCP_CATALOG", path.to_str().unwrap()), ("FORMAI_CATALOG_PUBKEY", &public(&k))]);
    assert_eq!(app(&listing, "formpdf")["released"], json!(false), "the catalogue lists formpdf with no release");
    assert_eq!(app(&listing, "formvis")["released"], json!(true));
    assert_eq!(app(&listing, "formwav")["released"], json!(true), "an app the catalogue does not list keeps the bundled flag");
}

#[test]
fn a_catalogue_with_one_changed_byte_is_not_used() {
    let s = Sandbox::new("tampered");
    let k = key(22);
    let body = catalogue(&[product("formvis", false, Some("9.8.7"))]);
    let path = write_catalogue(&s.root, &body, Some(&k));
    let mut tampered = body.into_bytes();
    let at = tampered.len() / 2;
    tampered[at] ^= 0x01;
    std::fs::write(&path, tampered).unwrap();
    let listing = s.json(&["apps"], &[("FORMMCP_CATALOG", path.to_str().unwrap()), ("FORMAI_CATALOG_PUBKEY", &public(&k))]);
    assert!(listing["source"].as_str().unwrap().contains("signature"), "{}", listing["source"]);
    assert_ne!(app(&listing, "formvis")["version"], "9.8.7");
    assert_eq!(app(&listing, "formvis")["mcp"], json!(true), "the bundled flag stays when the catalogue is refused");
}

#[test]
fn a_catalogue_signed_by_another_key_is_not_used() {
    let s = Sandbox::new("other-key");
    let body = catalogue(&[product("formvis", false, Some("9.8.7"))]);
    let path = write_catalogue(&s.root, &body, Some(&key(23)));
    let listing = s.json(&["apps"], &[("FORMMCP_CATALOG", path.to_str().unwrap()), ("FORMAI_CATALOG_PUBKEY", &public(&key(24)))]);
    assert_ne!(app(&listing, "formvis")["version"], "9.8.7");
}

#[test]
fn an_unsigned_catalogue_is_used_only_when_allowed() {
    let s = Sandbox::new("unsigned");
    let body = catalogue(&[product("formvis", true, Some("9.8.7"))]);
    let path = write_catalogue(&s.root, &body, None);
    let refused = s.json(&["apps"], &[("FORMMCP_CATALOG", path.to_str().unwrap())]);
    assert!(refused["source"].as_str().unwrap().contains("not signed"));
    let allowed = s.json(&["apps"], &[("FORMMCP_CATALOG", path.to_str().unwrap()), ("FORMMCP_ALLOW_UNSIGNED", "1")]);
    assert_eq!(app(&allowed, "formvis")["version"], "9.8.7");
}

#[test]
fn a_catalogue_over_plain_http_elsewhere_is_refused_without_a_request() {
    let s = Sandbox::new("plain-http");
    let started = std::time::Instant::now();
    let listing = s.json(&["apps"], &[("FORMMCP_CATALOG", "http://198.51.100.7/apps.json"), ("FORMMCP_ALLOW_UNSIGNED", "1")]);
    assert!(listing["source"].as_str().unwrap().contains("is not https"), "{}", listing["source"]);
    assert!(started.elapsed() < std::time::Duration::from_secs(5));
}

#[test]
fn reach_sees_only_installs_and_checkouts_on_this_computer() {
    let s = Sandbox::new("reach");
    let nothing = s.json(&["reach"], &[]);
    assert!(nothing["apps"].as_array().unwrap().iter().all(|r| r["reach"]["route"].is_null()), "nothing is reachable in an empty sandbox");

    std::fs::write(s.path("portal/installed.json"), json!({ "installs": [{ "product": "formvis", "channel": "stable" }, { "product": "formcut", "channel": "beta" }] }).to_string()).unwrap();
    let portal = s.path("bin/formportal-cli");
    std::fs::write(&portal, "#!/bin/sh\nexit 0\n").unwrap();
    make_executable(&portal);
    std::fs::create_dir_all(s.path("dev/formpdf")).unwrap();
    let launcher = s.path("dev/formpdf/formpdf");
    std::fs::write(&launcher, "#!/bin/sh\nexit 0\n").unwrap();
    make_executable(&launcher);

    let reach = s.json(&["reach"], &[("FORMMCP_DEV_ROOTS", s.path("dev").to_str().unwrap())]);
    let row = |id: &str| reach["apps"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap().clone();
    assert_eq!(row("formvis")["reach"]["installed"], json!(true));
    assert_eq!(row("formvis")["reach"]["route"]["via"], "formportal");
    assert_eq!(row("formcut")["reach"]["installed"], json!(false), "only stable installs count");
    assert_eq!(row("formpdf")["reach"]["route"]["via"], "dev");
    for r in reach["apps"].as_array().unwrap() {
        if r["mcp"] == json!(false) {
            assert!(r["reach"]["route"].is_null(), "{} has no MCP server and no route", r["id"]);
        }
    }
}

#[test]
fn suggest_puts_the_app_that_fits_first() {
    let s = Sandbox::new("suggest");
    let cases = [
        ("redact every email address in this contract", &["formpdf"][..]),
        ("clean the hum out of a podcast recording", &["formwav"]),
        ("key out a green screen and add motion blur", &["formvfx"]),
        ("find the duplicate photos in my library", &["formlit", "formdam"]),
        ("make my holiday photos look like film", &["formlit", "formvis"]),
        ("make a three second animated logo sting", &["formvfx"]),
        ("turn these meeting notes into a ten slide deck", &["formslide"]),
        ("convert a folder of MOV files to H.264 MP4", &["formencoder"]),
        ("cut the silences out of this interview video", &["formcut"]),
        ("remove the noise from a voice recording", &["formwav"]),
    ];
    for (task, fits) in cases {
        let answer = s.json(&["suggest", task], &[]);
        let first = answer["apps"][0]["id"].as_str().unwrap_or_default().to_string();
        assert!(fits.contains(&first.as_str()), "{task:?} suggested {first:?}: {answer}");
    }
}

#[cfg(unix)]
fn make_executable(path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[cfg(not(unix))]
fn make_executable(_: &std::path::Path) {}

#[test]
fn a_checkout_script_on_windows_runs_without_a_cmd_line_and_odd_paths_are_refused() {
    use formmcp_core::reach::Route;
    use std::path::PathBuf;
    let dev = |path: &str| Route::Dev { checkout: PathBuf::from("C:\\dev\\formvis"), command: PathBuf::from(path) };

    let (program, args, dir) = dev("C:\\dev\\R&D tools\\formvis\\formvis.bat").command_on(true).expect("a plain path is run");
    assert_eq!(program, PathBuf::from("C:\\dev\\R&D tools\\formvis\\formvis.bat"));
    assert_eq!(args, vec!["mcp".to_string()]);
    assert_eq!(dir, Some(PathBuf::from("C:\\dev\\formvis")));

    for odd in ["C:\\dev\\100%\\formvis\\formvis.bat", "C:\\dev\\a\nb\\formvis.bat", "C:\\dev\\a\u{7f}\\formvis.bat", "C:\\dev\\a\tb\\formvis.bat"] {
        let refused = dev(odd).command_on(true);
        assert!(refused.is_err(), "{odd:?} was run: {refused:?}");
    }
    assert!(dev("/home/me/dev/100%/formvis").command_on(false).is_ok());
}
