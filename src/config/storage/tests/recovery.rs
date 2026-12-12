use super::*;

#[test]
fn large_malformed_future_and_over_limit_files_are_preserved_in_place() {
    let future = future_config();
    for (json, len, kind) in [
        ("{", SMALL_CONFIG_BYTES + 1, io::ErrorKind::FileTooLarge),
        (
            future.as_str(),
            SMALL_CONFIG_BYTES + 1,
            io::ErrorKind::Unsupported,
        ),
        (
            "{}",
            MAX_CONFIG_FILE_BYTES as usize + 1,
            io::ErrorKind::FileTooLarge,
        ),
    ] {
        let mut original = json.as_bytes().to_vec();
        original.resize(len, b' ');
        TestDir::containing(&original).assert_startup_and_save_protect_file(kind, original);
    }
}

#[test]
fn utf8_bom_preserves_settings_on_reload_and_startup() {
    let original = concat!(
        "\u{feff}",
        r#"{"targets":[{"name":"game.exe","note":"메모","managed_muted":true}]}"#
    );
    let dir = TestDir::containing(original);
    let live = load_existing_from_path(&dir.config()).unwrap();
    assert_eq!(live.targets.len(), 1);
    let target = &live.targets[0];
    assert_eq!(target.name.as_ref(), "game.exe");
    assert_eq!(target.note.as_deref(), Some("메모"));
    assert!(target.managed_muted);

    let startup = dir.startup_load();
    assert!(startup.recovered_error.is_none());
    assert_eq!(startup.config, live);
    dir.assert_preserved(original);
}

#[test]
fn root_arrays_follow_malformed_file_recovery() {
    for original in ["[]", "\u{feff}\r\n  [\"unrelated.exe\"]"] {
        let dir = TestDir::containing(original);
        let error = dir.load_error();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        let detail = error.to_string();
        assert!(detail.contains("root is an array (expected a JSON object)"));
        assert!(!detail.contains("unrelated.exe"));
        dir.assert_preserved(original);

        let startup = dir.startup_load();
        assert!(startup.recovered_error.is_some());
        assert_eq!(startup.config, AppConfig::default());
        dir.assert_recovered(original);
    }
}

#[test]
fn invalid_config_load_reports_recovery() {
    let original = "\u{feff}{not valid json";
    let dir = TestDir::new();
    assert!(load_at_startup_from_path(&dir.config()).unwrap().is_none());
    dir.write_config(original);

    let loaded = dir.startup_load();

    assert!(
        loaded
            .recovered_error
            .unwrap()
            .to_string()
            .contains("line 1 column 2")
    );
    assert_eq!(loaded.config, AppConfig::default());
    assert!(dir.startup_load().recovered_error.is_none());
    dir.assert_recovered(original);
}

#[test]
fn recovery_identifies_the_setting_without_disclosing_its_value() {
    let original = "{\n  \"theme\": \"ocean\",\n  \"targets\": [{\"name\": \"unrelated.exe\", \"note\": \"other settings\"}]\n}";
    let dir = TestDir::containing(original);
    let loaded = dir.startup_load();
    let detail = loaded.recovered_error.unwrap().to_string();
    for expected in ["theme = a string", "\"light\"", "\"dark\"", "\"system\""] {
        assert!(detail.contains(expected), "{detail}");
    }
    assert!(
        !detail.contains("ocean")
            && !detail.contains("unrelated.exe")
            && !detail.contains("other settings"),
        "{detail}"
    );
    dir.assert_recovered(original);
}

#[test]
fn setting_details_identify_the_field_and_type_without_quoting_input() {
    for (input, field, expected) in [
        (
            r#"{"start_minimized":"yes","launch_on_startup":"no"}"#,
            "launch_on_startup = a string",
            "true or false",
        ),
        (
            r#"{"theme":0,"targets":[null]}"#,
            "targets[0] = null",
            "app object",
        ),
        (
            r#"{"targets":[null],"language":0}"#,
            "language = a number",
            "\"zh-hans\"",
        ),
        (
            r#"{"start_minimized":"no"}"#,
            "start_minimized = a string",
            "true or false",
        ),
        (
            r#"{"language":false}"#,
            "language = a boolean",
            "\"zh-hans\"",
        ),
        (
            r#"{"language":{"en":true}}"#,
            "language = an object",
            "\"en\"",
        ),
        (
            r#"{"language":{"ko":null},"theme":{"dark":null},"window_size":1.5}"#,
            "window_size = a number",
            "width",
        ),
        (
            r#"{"theme":"red","theme":"ocean"}"#,
            "theme = a string",
            "\"dark\"",
        ),
        (
            r#"{"targets":[{"name":"unrelated.exe","note":"other settings"},{"name":"two.exe","pid":"42"}]}"#,
            "targets[1].pid = a string",
            "32-bit integer",
        ),
        (
            r#"{"targets":[{"note":"other settings"}]}"#,
            "targets[0].name = <missing>",
            "filename",
        ),
        (
            r#"{"window_size":{"width":800,"height":"large"}}"#,
            "window_size.height = a string",
            "integer",
        ),
        (
            r#"{"hide_to_tray_on_close":[0,1]}"#,
            "hide_to_tray_on_close = an array",
            "true or false",
        ),
        (
            r#"{"targets":{"name":"unrelated.exe","note":"other settings"}}"#,
            "targets = an object",
            "an array of registered apps",
        ),
        (
            r#"{"window_size":"wide"}"#,
            "window_size = a string",
            r#"{"width":800,"height":600}, or null"#,
        ),
        (
            r#"{"window_position":42}"#,
            "window_position = a number",
            r#"{"x":100,"y":100}, or null"#,
        ),
    ] {
        let detail = AppConfig::from_file_bytes(input.as_bytes())
            .unwrap_err()
            .to_string();
        assert!(
            detail.contains(field) && detail.contains(expected),
            "{detail}"
        );
        assert!(
            !detail.contains("unrelated.exe") && !detail.contains("other settings"),
            "{detail}"
        );
    }
}

#[test]
fn unreadable_paths_are_preserved_on_startup_reload_and_save() {
    let dir = TestDir::new();
    let path = dir.config();
    fs::create_dir(&path).unwrap();
    assert!(load_at_startup_from_path(&path).is_err());
    assert!(load_existing_from_path(&path).is_err());
    assert!(dir.save(&AppConfig::default()).is_err());
    assert!(path.is_dir());
    assert!(dir.invalid_backups().is_empty());
}

#[test]
fn malformed_existing_load_can_be_recovered_by_guarded_save() {
    let broken = "{not valid json";
    let dir = TestDir::containing(broken);

    let (stamp, original) = dir.invalid_snapshot();
    assert!(dir.repair_snapshot(stamp, &original).is_some());
    dir.assert_recovered(broken);
}

#[test]
fn files_with_unsupported_versions_are_preserved_on_load_and_save() {
    for version in [1, 2, 5, 6, 8, 9, CONFIG_VERSION + 1] {
        for (prefix, targets) in [
            ("", r#"[{"name":"game.exe"}]"#),
            ("\u{feff}", r#"[{"name":"game.exe"}]"#),
            ("", r#""different schema""#),
        ] {
            let original = format!(r#"{prefix}{{"version":{version},"targets":{targets}}}"#);
            let dir = TestDir::containing(&original);
            assert_eq!(dir.load_error().kind(), io::ErrorKind::Unsupported);
            let error =
                dir.assert_startup_and_save_protect_file(io::ErrorKind::Unsupported, original);
            assert!(
                error
                    .to_string()
                    .contains(&format!("settings version {version}"))
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn a_sharing_violation_preserves_the_original_without_accumulating_invalid_backups() {
    use std::os::windows::fs::OpenOptionsExt;
    let dir = TestDir::containing("{broken");
    let path = dir.config();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(3)
        .open(&path)
        .unwrap();
    for _ in 0..3 {
        assert!(dir.save(&AppConfig::default()).is_err());
        dir.assert_preserved(b"{broken");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }
    drop(held);
    dir.save(&AppConfig::default()).unwrap();
    assert_eq!(dir.invalid_backups().len(), 1);
}
