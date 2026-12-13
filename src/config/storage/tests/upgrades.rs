use super::*;

fn released_registrations(version: u32, targets: &impl serde::Serialize) -> Vec<u8> {
    let mut json = serde_json::json!({
        "version": version, "language": "en", "window_position": null, "polling_interval_ms": 3000,
        "launch_on_startup": false, "start_minimized": true, "targets": targets
    });
    if matches!(version, 3 | 4) {
        json["restore_muted_on_exit"] = true.into();
    }
    serde_json::to_vec_pretty(&json).unwrap()
}

#[test]
fn first_release_registrations_can_be_saved_again_after_mute_markers_exceed_the_file_limit() {
    let mut targets: Vec<_> = (0..3_300)
        .map(|i| raw_target(format!("{i:x}.exe")))
        .collect();
    targets.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    let original = released_registrations(3, &targets);
    assert!(original.len() > SMALL_CONFIG_BYTES && original.len() as u64 <= MAX_CONFIG_FILE_BYTES);
    let dir = TestDir::containing(&original);
    let mut config = dir.reload();
    assert_eq!(*config.targets, targets);
    dir.assert_preserved(original);

    config.targets_mut()[0].managed_muted = true;
    assert!(config.set_target_note_at(0, "첫 게임"));
    dir.round_trip(&config);
    let saved = dir.read_config();
    let stamp = dir.stamp();
    for registration in config.targets_mut() {
        registration.managed_muted = true;
    }
    assert!(serde_json::to_vec(&config).unwrap().len() as u64 > MAX_CONFIG_FILE_BYTES);
    let save_markers =
        |config: &AppConfig| dir.guarded_save(config, stamp.clone(), MuteMarkersOnly);
    assert_eq!(
        save_markers(&config).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    dir.assert_preserved(saved);

    config.clear_mute_recovery();
    assert!(save_markers(&config).unwrap().is_some());
    assert_eq!(dir.reload(), config);
}

#[test]
fn large_registrations_survive_upgrade_and_restart_for_every_supported_version() {
    let note = "가".repeat(MAX_TARGET_NOTE_CHARS);
    let targets: Vec<_> = (0..200)
        .map(|i| serde_json::json!({"name": format!("game{i:03}.exe"), "note": note}))
        .collect();
    for version in [3, 4, 7, CONFIG_VERSION] {
        let bytes = released_registrations(version, &targets);
        assert!(bytes.len() > SMALL_CONFIG_BYTES && bytes.len() as u64 <= MAX_CONFIG_FILE_BYTES);
        let dir = TestDir::containing(&bytes);
        let mut config = dir.reload();
        dir.assert_preserved(&bytes);
        assert_eq!(config.version, CONFIG_VERSION);
        assert_eq!(config.targets.len(), targets.len());
        assert!(
            config
                .targets
                .iter()
                .all(|t| t.note.as_deref() == Some(note.as_str()))
        );
        config.window_position = Some(WindowPosition::new(-1200, 1100));
        config.window_size = Some(WindowSize::new(640, 480));
        config.targets_mut()[0].managed_muted = true;
        dir.round_trip(&config);
    }
}

#[test]
fn released_settings_keep_pid_notes_and_mute_markers_after_upgrade() {
    let dir = TestDir::containing(br#"{"version":7,"theme":"dark","start_minimized":false,"targets":[{"name":"game.exe","note":"test","managed_muted":true},{"name":"game.exe","pid":73,"enabled":false}]}"#);
    let config = dir.reload();
    assert_eq!(config.version, CONFIG_VERSION);
    assert_eq!(config.theme, crate::config::ThemePreference::Dark);
    assert!(!config.start_minimized);
    assert_eq!(config.targets[0].note.as_deref(), Some("test"));
    assert!(config.targets[0].managed_muted);
    assert_eq!(config.targets[1].pid, Some(73));
    assert!(!config.targets[1].enabled);
    dir.round_trip(&config);
}

#[test]
fn repeated_legacy_keys_keep_the_last_value_and_future_schemas_remain_protected() {
    let config = AppConfig::from_file_bytes(
        br#"{"version":4,"version":7,"targets":[{"name":4,"name":"game.exe"}]}"#,
    )
    .unwrap();
    assert_eq!(config.targets[0].name.as_ref(), "game.exe");
    let future = br#"{"targets":"new representation","version":4294967296}"#;
    assert_eq!(
        AppConfig::from_file_bytes(future).unwrap_err().kind(),
        io::ErrorKind::Unsupported
    );
}
