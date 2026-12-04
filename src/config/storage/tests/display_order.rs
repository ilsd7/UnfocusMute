use super::*;

#[test]
fn moved_rows_keep_their_identity_and_order_after_restart() {
    let dir = TestDir::new();
    let mut config = config(&["chat.exe", "game.exe"]);
    config.add_pid_target("game.exe", 7);
    config.set_target_note_at(2, "PID only");
    config.targets_mut()[2].managed_muted = true;

    assert_eq!(
        config.move_target_row(2, 0).unwrap().target.key(),
        ("game.exe", Some(7))
    );
    assert_eq!(config.target_display_order(), [2, 0, 1]);
    assert_eq!(
        config.move_target_row(1, 2).unwrap().target.key(),
        ("chat.exe", None)
    );
    assert_eq!(config.target_display_order(), [2, 1, 0]);
    let before = config.clone();
    for (source, destination) in [(1, 1), (2, 2), (3, 0), (0, 3)] {
        assert!(config.move_target_row(source, destination).is_none());
    }
    assert_eq!(config, before);
    let mut loaded = dir.round_trip(&config);
    assert!(loaded.add_target("aaa.exe"));
    let rows = loaded.target_display_order();
    let pid_target = &loaded.targets[rows[0]];
    assert_eq!(pid_target.pid, Some(7));
    assert_eq!(pid_target.note.as_deref(), Some("PID only"));
    assert!(pid_target.managed_muted);
    assert_eq!(loaded.targets[rows[3]].name.as_ref(), "aaa.exe");
    assert!(!loaded.add_pid_target("game.exe", 7));
}

#[test]
fn removing_a_row_preserves_custom_order_across_reload() {
    let dir = TestDir::new();
    let mut config = config(&["a.exe", "b.exe", "c.exe", "d.exe"]);
    config.move_target_row(2, 0).unwrap();
    assert!(config.remove_target_at(0));
    dir.round_trip(&config);

    config.move_target_row(2, 0).unwrap();
    assert_eq!(config.target_display_order(), [2, 1, 0]);
}

#[test]
fn reordering_a_large_list_stays_within_the_existing_size_limit() {
    let dir = TestDir::new();
    let mut config = AppConfig {
        targets: (0..2_000)
            .map(|i| raw_target(format!("app{i:04}.exe")))
            .collect::<Vec<_>>()
            .into(),
        ..Default::default()
    };
    let before = serialize_config(&config, Full).unwrap().bytes.len();
    assert!(serde_json::to_vec_pretty(&config).unwrap().len() > SMALL_CONFIG_BYTES);
    assert!(before <= SMALL_CONFIG_BYTES);
    config.move_target_row(0, 1).unwrap();
    dir.save(&config).unwrap();
    let stored = dir.read_config();
    assert!(stored.len() < before + 64);
    assert!(!String::from_utf8_lossy(&stored).contains("display_order"));
    assert_eq!(dir.reload(), config);
}

#[test]
fn mute_marker_saves_reload_sparse_display_ranks() {
    let dir = TestDir::containing(
        br#"{"custom_target_order":true,"targets":[{"name":"b.exe"},{"name":"invalid"},{"name":"a.exe"}]}"#,
    );
    let (stamp, bytes) = dir.snapshot();
    let mut config = AppConfig::from_file_bytes(&bytes).unwrap();
    assert_eq!(config.targets[0].display_order_key(), 2);
    config.targets_mut()[0].managed_muted = true;
    assert_eq!(
        dir.guarded_save(&config, Some(stamp), None, MuteMarkersOnly)
            .unwrap(),
        Some(ConfigSourceStamp::Unknown)
    );
    let reloaded = dir.reload();
    assert_eq!(
        reloaded.target_display_order(),
        config.target_display_order()
    );
    assert_eq!(reloaded.targets[0].display_order_key(), 1);
    assert!(reloaded.targets[0].managed_muted);
}
