use super::*;
#[cfg(windows)]
use crate::config::storage::replace_file::{exchange_file, restore_external_config};

#[test]
fn config_file_stamp_fingerprints_same_length_content_changes() {
    let dir = TestDir::containing("alpha");
    let (first, bytes) = dir.snapshot();
    let matches_original = || snapshot_matches(&dir.config(), Some((first, &bytes))).unwrap();
    assert!(matches_original());
    dir.write_config("bravo");
    dir.set_modified(first.modified);
    let second = dir.stamp().unwrap();

    assert_eq!(first.len, second.len);
    assert_eq!(first.modified, second.modified);
    assert!(!matches_original());
    assert!(first.fingerprint.is_some());
    assert!(second.fingerprint.is_some());
    assert_ne!(first.fingerprint, second.fingerprint);
}

#[cfg(windows)]
#[test]
fn config_stamp_cache_refreshes_after_directory_change_notification() {
    let dir = TestDir::containing("alpha");
    let path = dir.config();
    let mut cache = ConfigStampCache::default();
    let first = cache.current(&path).unwrap();

    let file = fs::File::open(&path).unwrap();
    file.try_lock().unwrap();
    assert!(fs::read(&path).is_err());
    assert_eq!(cache.current(&path), Some(first));
    drop(file);
    dir.write_config("bravo");

    let second = (0..50).find_map(|_| {
        let stamp = cache.current(&path);
        if stamp != Some(first) {
            stamp
        } else {
            std::thread::sleep(std::time::Duration::from_millis(10));
            None
        }
    });

    assert!(second.is_some());
    assert_ne!(first.fingerprint, second.unwrap().fingerprint);
}

#[test]
fn replace_file_replaces_existing_destination() {
    let dir = TestDir::containing("old");
    let temp_path = dir.write_file("config.json.tmp", "new");

    assert!(commit_file(&temp_path, &dir.config(), dir.stamp(), b"new", Full).unwrap());

    assert_eq!(fs::read_to_string(dir.config()).unwrap(), "new");
    assert!(!temp_path.exists());
}

#[cfg(windows)]
#[test]
fn last_moment_external_edit_is_returned_to_the_merge_path() {
    let dir = TestDir::containing("base");
    let path = dir.config();
    let expected = dir.stamp();
    let next = dir.write_file("proposed.tmp", "local");
    dir.write_config("editor");

    let assert_not_committed = |stamp| {
        assert!(!commit_file(&next, &path, stamp, b"local", Full).unwrap());
        assert_eq!(dir.read_config(), b"editor");
    };
    assert_not_committed(expected);

    fs::write(&next, "local").unwrap();
    assert_not_committed(None);
}

#[cfg(windows)]
#[test]
fn a_second_editor_save_stays_active_during_conflict_recovery() {
    let dir = TestDir::containing("first edit");
    let path = dir.config();
    let next = dir.write_file("proposed.tmp", "local");
    let previous = exchange_file(&path, &next).unwrap();
    fs::write(&next, "latest edit").unwrap();
    fs::rename(&next, &path).unwrap();

    restore_external_config(&path, previous, b"local").unwrap();
    assert_eq!(dir.read_config(), b"latest edit");
}

#[cfg(windows)]
#[test]
fn failed_conflict_recovery_reports_only_the_backup_file_name() {
    let dir = TestDir::new();
    let backup = dir.write_file("config.previous-test.json", "editor");
    let detail = restore_external_config(&dir.config(), backup.clone(), b"local")
        .unwrap_err()
        .to_string();
    assert_eq!(fs::read(&backup).unwrap(), b"editor");
    assert!(detail.contains("config.previous-test.json"));
    assert!(!detail.contains(dir.path().to_string_lossy().as_ref()));
}

#[test]
fn guarded_writes_preserve_external_replacements() {
    let broken = b"{not valid json".as_slice();
    let future = future_config();
    for (mode, original, backup) in [
        (Full, broken, Some(broken)),
        (Full, b"{}", None),
        (MuteMarkersOnly, b"{}", None),
    ] {
        let dir = TestDir::containing(original);
        let stamp = dir.stamp();
        dir.write_config(&future);
        let saved = dir
            .guarded_save(&AppConfig::default(), stamp, backup, mode)
            .unwrap();
        assert!(saved.is_none());
        dir.assert_preserved(&future);
    }
}

#[test]
fn a_repaired_file_is_not_backed_up_or_overwritten_using_an_old_parse() {
    let dir = TestDir::containing(br#"!"targets":[]}"#);
    let (stamp, bytes) = dir.invalid_snapshot();
    let repaired = br#"{"targets":[]}"#;
    dir.write_config(repaired);
    dir.set_modified(stamp.modified);
    assert_eq!(stamp.len, repaired.len() as u64);
    assert!(dir.repair_snapshot(stamp, &bytes).is_none());
    dir.assert_preserved(repaired);
}

#[test]
fn save_does_not_overwrite_existing_temp_config() {
    let dir = TestDir::new();
    let existing_temp = dir.write_file("config.json.tmp", "keep");

    dir.save(&AppConfig::default()).unwrap();

    dir.assert_version_written();
    assert_eq!(fs::read_to_string(existing_temp).unwrap(), "keep");
    let temp_files = fs::read_dir(dir.path())
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        .count();
    assert_eq!(temp_files, 1);
}

#[test]
fn save_writes_sanitized_config_snapshot() {
    let dir = TestDir::new();
    let config = AppConfig {
        version: 0,
        polling_interval_ms: 1,
        targets: vec![
            TargetProcess {
                note: Some("  primary\twindow  ".into()),
                ..raw_target("Game.EXE")
            },
            TargetProcess {
                managed_muted: true,
                ..raw_target("game.exe")
            },
            raw_target("system"),
        ]
        .into(),
        ..AppConfig::default()
    };

    assert_eq!(
        dir.guarded_save(&config, None, None, Full).unwrap(),
        Some(ConfigSourceStamp::Unknown)
    );
    let saved = load_existing_from_path(&dir.config()).unwrap();

    assert_eq!(saved.version, CONFIG_VERSION);
    assert_eq!(saved.polling_interval_ms, MIN_POLLING_INTERVAL_MS);
    assert_eq!(saved.targets.len(), 1);
    assert_eq!(saved.targets[0].name.as_ref(), "game.exe");
    assert_eq!(saved.targets[0].note.as_deref(), Some("primary window"));
    assert!(saved.targets[0].managed_muted);
}

#[test]
fn mute_marker_saves_stamp_the_written_bytes_and_preserve_display_order() {
    let dir = TestDir::new();
    let path = dir.config();
    let mut config = config(&["game.exe", "other.exe"]);
    config.set_target_note_at(0, "게임");
    let save =
        |config: &AppConfig, mode| dir.guarded_save(config, dir.stamp(), None, mode).unwrap();
    for custom_order in [false, true] {
        if custom_order {
            config.move_target_row(1, 0).unwrap();
        }
        let full = save(&config, Full);
        assert_eq!(full, Some(dir.stamp().into()));
        config.targets_mut()[0].managed_muted = !custom_order;
        let saved = save(&config, MuteMarkersOnly);
        let Some(ConfigSourceStamp::Present(written)) = saved else {
            panic!("expected a stamp for the saved mute markers");
        };
        assert_eq!(dir.stamp(), Some(written));
        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            contents.as_bytes(),
            serialize_config(&config, Full).unwrap().bytes
        );
        assert_eq!(dir.reload(), config);
        fs::write(&path, contents.replace("game.exe", "edit.exe")).unwrap();
        dir.set_modified(written.modified);
        let edited = dir.stamp().unwrap();
        assert_eq!(
            (edited.len, edited.modified),
            (written.len, written.modified)
        );
        assert_ne!(edited.fingerprint, written.fingerprint);
    }
}
