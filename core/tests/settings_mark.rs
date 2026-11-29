use formmcp_core::{extensions, settings};

#[test]
fn an_unreadable_settings_file_gives_no_mark_to_put_back_later() {
    let home = std::env::temp_dir().join(format!("formmcp-settings-mark-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::env::set_var("FORMMCP_HOME", &home);

    let fresh = extensions::settings_mark().expect("a missing file marks the defaults");
    assert!(serde_json::from_str::<settings::Settings>(&fresh).is_ok(), "{fresh}");

    std::fs::create_dir_all(&home).unwrap();
    let broken = "{ \"expose\": [\"formvis\"], }\n";
    std::fs::write(settings::path(), broken).unwrap();
    let mark = extensions::settings_mark();
    assert!(mark.as_ref().is_err_and(|e| e.contains("could not be read")), "{mark:?}");
    assert!(extensions::settings_restore(&fresh).is_err());
    assert_eq!(std::fs::read_to_string(settings::path()).unwrap(), broken);
    let _ = std::fs::remove_dir_all(&home);
}
