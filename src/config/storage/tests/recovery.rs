use super::*;
use std::io::ErrorKind::{FileTooLarge, InvalidData, Unsupported};

#[test]
fn large_malformed_future_and_over_limit_files_are_preserved_in_place() {
    let future = future_config();
    for (json, len, kind) in [
        ("{", SMALL_CONFIG_BYTES + 1, FileTooLarge),
        (future.as_str(), SMALL_CONFIG_BYTES + 1, Unsupported),
        ("{}", MAX_CONFIG_FILE_BYTES as usize + 1, FileTooLarge),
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

#[track_caller]
fn assert_detail(error: io::Error, expected: &[&str]) {
    assert_eq!(error.kind(), InvalidData);
    let detail = error.to_string();
    for &text in expected {
        assert!(detail.contains(text), "{text:?} missing in {detail}");
    }
    for private in ["unrelated.exe", "other settings", "ocean"] {
        assert!(!detail.contains(private), "{detail}");
    }
}

#[test]
fn malformed_files_are_reported_on_reload_and_backed_up_once_on_startup() {
    let theme = r#"{
        "theme": "ocean",
        "targets": [{"name": "unrelated.exe", "note": "other settings"}]
    }"#;
    let root = &["root is an array (expected a JSON object)"][..];
    for (original, expected) in [
        ("[]", root),
        ("\u{feff}\r\n  [\"unrelated.exe\"]", root),
        ("\u{feff}{not valid json", &["line 1 column 2"]),
        (
            theme,
            &["theme = a string", "\"light\"", "\"dark\"", "\"system\""],
        ),
    ] {
        let dir = TestDir::new();
        assert!(load_at_startup_from_path(&dir.config()).unwrap().is_none());
        dir.write_config(original);
        assert_detail(dir.load_error(), expected);
        dir.assert_preserved(original);

        let startup = dir.startup_load();
        assert_detail(startup.recovered_error.unwrap(), expected);
        assert_eq!(startup.config, AppConfig::default());
        assert!(dir.startup_load().recovered_error.is_none());
        dir.assert_recovered(original);
    }
}

#[test]
fn setting_details_identify_the_field_and_type_without_quoting_input() {
    #[track_caller]
    fn reject(json: &str, field: &str, expected: &str) {
        let error = AppConfig::from_file_bytes(json.as_bytes()).unwrap_err();
        assert_detail(error, &[field, expected]);
    }
    // 입력 순서가 다르거나 키가 중복돼도 설정 이름 순으로 첫 오류를 보고
    let flags = r#"{"start_minimized":"yes","launch_on_startup":"no"}"#;
    let target = r#"{"theme":0,"targets":[null]}"#;
    let language = r#"{"targets":[null],"language":0}"#;
    let repeated = r#"{"theme":"red","theme":"ocean"}"#;
    reject(flags, "launch_on_startup = a string", "true or false");
    reject(target, "targets[0] = null", "app object");
    reject(language, "language = a number", r#""zh-hans""#);
    reject(repeated, "theme = a string", r#""dark""#);

    for key in [
        "start_minimized",
        "launch_on_startup",
        "hide_to_tray_on_close",
        "custom_target_order",
    ] {
        for (value, kind) in [
            (r#""no""#, "a string"),
            ("[0,1]", "an array"),
            ("null", "null"),
        ] {
            let input = format!(r#"{{"{key}":{value}}}"#);
            reject(&input, &format!("{key} = {kind}"), "true or false");
        }
    }
    for (value, kind) in [("false", "a boolean"), (r#"{"en":true}"#, "an object")] {
        let input = format!(r#"{{"language":{value}}}"#);
        let error = AppConfig::from_file_bytes(input.as_bytes()).unwrap_err();
        assert_detail(
            error,
            &[&format!("language = {kind}"), r#""en""#, r#""zh-hans""#],
        );
    }
    let dimensions = r#"{"language":{"ko":null},"theme":{"dark":null},"window_size":1.5}"#;
    let bad_height = r#"{"window_size":{"width":800,"height":"large"}}"#;
    reject(dimensions, "window_size = a number", "width");
    reject(bad_height, "window_size.height = a string", "integer");
    let size = r#"{"width":800,"height":600}, or null"#;
    let position = r#"{"x":100,"y":100}, or null"#;
    reject(r#"{"window_size":"wide"}"#, "window_size = a string", size);
    reject(
        r#"{"window_position":42}"#,
        "window_position = a number",
        position,
    );

    let pid = r#"{"targets":[{"name":"unrelated.exe","note":"other settings"},{"name":"two.exe","pid":"42"}]}"#;
    let missing = r#"{"targets":[{"note":"other settings"}]}"#;
    let object = r#"{"targets":{"name":"unrelated.exe"}}"#;
    reject(pid, "targets[1].pid = a string", "32-bit integer");
    reject(missing, "targets[0].name = <missing>", "filename");
    reject(object, "targets = an object", "an array of registered apps");
}

#[test]
fn duplicate_keys_use_the_last_value_but_require_valid_json_throughout() {
    let load = |s: &str| AppConfig::from_file_bytes(s.as_bytes());
    let config =
        load(r#"{"theme":"bad","theme":"light","targets":[{"name":null,"name":"game.exe"}]}"#)
            .unwrap();
    assert_eq!(config.theme, ThemePreference::Light);
    assert_eq!(
        config.targets,
        crate::fixtures::config(&["game.exe"]).targets
    );
    assert!(load(r#"{"ignored":"\ud800"}"#).is_ok());
    let bad = r#"{"theme":"bad","theme":"light","ignored":"\ud800"}"#;
    assert_eq!(load(bad).unwrap_err().kind(), InvalidData);
    let future = r#"{"language":0,"version":18446744073709551615}"#;
    assert_eq!(load(future).unwrap_err().kind(), Unsupported);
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

    let stamp = dir.invalid_snapshot();
    assert!(dir.repair_snapshot(stamp).is_some());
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
            assert_eq!(dir.load_error().kind(), Unsupported);
            let error = dir.assert_startup_and_save_protect_file(Unsupported, original);
            let supported = crate::config::SUPPORTED_VERSIONS;
            assert_eq!(
                error.to_string(),
                format!("unsupported settings version {version} (supported: {supported:?})")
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
