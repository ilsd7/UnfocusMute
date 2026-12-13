use super::super::config_sync::sync_startup_setting;
use super::super::status::{IssueState, StatusIssue};
use super::{ConfigReload, ConfigSaveIntent, ConfigStore, LaunchOrigin, StartupSetting};
use crate::config::{
    AppConfig, ConfigFileStamp, ConfigSourceStamp, ConfigWriteMode, WindowPosition, WindowSize,
};

use crate::fixtures::{TestDir, config};

fn confirmed_store(config: &AppConfig) -> ConfigStore {
    ConfigStore::new(config, LaunchOrigin::Confirmed(ConfigSourceStamp::Unknown))
}

#[test]
fn auto_start_follows_only_committed_settings() {
    let base = AppConfig::default();
    let draft = AppConfig {
        launch_on_startup: true,
        start_minimized: false,
        ..base.clone()
    };
    let mut store = ConfigStore::new(&draft, LaunchOrigin::WaitingForReadableFile);
    let dir = TestDir::new();
    let read = |store: &mut ConfigStore| match store.read_if_changed(&dir.config(), true).unwrap() {
        ConfigReload::Read(Some(config)) => config,
        _ => panic!("expected readable settings"),
    };
    let mut issues = IssueState::default();
    let mut fail_visible_once = true;
    let mut sync = |store: &mut ConfigStore, retry, expected| {
        let mut called = None;
        sync_startup_setting(store, &mut issues, retry, |setting| {
            called = Some(setting);
            if setting == StartupSetting::Minimized
                || (setting == StartupSetting::Visible && std::mem::take(&mut fail_visible_once))
            {
                Err("access denied".into())
            } else {
                Ok(())
            }
        });
        assert_eq!(called, expected);
        issues.contains(StatusIssue::StartupUpdateFailed)
    };
    sync(&mut store, None, None);
    assert_eq!(read(&mut store), base);
    sync(&mut store, None, None);

    dir.write_config(b"{}");
    assert_eq!(read(&mut store), base);
    sync(&mut store, None, Some(StartupSetting::Disabled));
    store.awaiting_initial_load = false;
    store.pending = Some(ConfigSaveIntent::Settings);
    sync(&mut store, None, None);
    store.record_saved(&base, ConfigSourceStamp::Unknown);
    sync(&mut store, None, None);

    store.pending = Some(ConfigSaveIntent::Settings);
    dir.write_config(br#"{"launch_on_startup":true}"#);
    let disk = read(&mut store);
    assert_eq!(store.merge_loaded_for_save(&draft, disk, None), None);
    let minimized = Some(StartupSetting::Minimized);
    assert!(sync(&mut store, None, minimized));
    assert!(sync(&mut store, None, None));
    for _ in 0..2 {
        assert!(sync(&mut store, minimized, minimized));
    }
    assert!(sync(&mut store, minimized, None));
    store.record_saved(&draft, ConfigSourceStamp::Unknown);
    let visible = Some(StartupSetting::Visible);
    assert!(sync(&mut store, None, visible));
    assert!(sync(&mut store, minimized, None));
    assert!(!sync(&mut store, visible, visible));
    assert!(!sync(&mut store, visible, None));
}

#[test]
fn first_read_during_a_save_preserves_final_registration_order_and_local_edits() {
    let mut final_disk = config(&["a.exe", "z.exe"]);
    final_disk.move_target_row(1, 0).unwrap();
    final_disk.targets_mut()[0].managed_muted = true;
    let mut preview = final_disk.clone();
    preview.add_target("removed.exe");
    preview.clear_mute_recovery();
    let mut store = ConfigStore::new(&preview, LaunchOrigin::WaitingForReadableFile);
    store.pending = Some(ConfigSaveIntent::Settings);
    let mut local = preview.clone();
    local.language = crate::i18n::Language::Ko;
    local.add_target("local.exe");
    assert!(store.awaiting_mute_records(&preview.targets));
    assert!(!store.awaiting_mute_records(&[crate::fixtures::target("local.exe")]));
    let merged = store
        .merge_loaded_for_save(&local, final_disk.clone(), None)
        .unwrap();
    let order: Vec<_> = merged
        .target_display_order()
        .into_iter()
        .map(|i| merged.targets[i].name.as_ref())
        .collect();
    assert_eq!(order, ["z.exe", "a.exe", "local.exe"]);
    assert!(merged.targets[0].managed_muted);
    assert_eq!(merged.language, local.language);
    assert_eq!(store.persisted(), &final_disk);
}

#[test]
fn first_read_reports_even_equal_settings_and_confirms_a_missing_file() {
    let config = config(&["game.exe"]);
    let mut store = ConfigStore::new(&config, LaunchOrigin::WaitingForReadableFile);
    let disk = AppConfig::from_file_bytes(br#"{"targets":[{"name":"game.exe"}]}"#).unwrap();
    let mut loaded = store.merge_loaded_for_save(&config, disk, None).unwrap();
    assert_eq!(config, loaded);
    assert!(std::rc::Rc::ptr_eq(
        &store.persisted.targets,
        &loaded.targets
    ));
    loaded.set_target_enabled_at(0, false);
    assert!(store.persisted.targets[0].enabled);
    assert!(
        matches!(store.decode_snapshot(None), ConfigReload::Read(Some(c)) if c == AppConfig::default())
    );
    store.awaiting_initial_load = false;
    assert_eq!(
        store.merge_loaded_for_save(&config, config.clone(), None),
        None
    );
    assert!(matches!(
        store.decode_snapshot(None),
        ConfigReload::Read(None)
    ));
}

#[test]
fn first_run_keeps_confirmed_defaults_when_an_editor_creates_the_file() {
    let base = AppConfig::default();
    let mut chosen = base.clone();
    chosen.language = crate::i18n::Language::Ko;
    let mut disk = base.clone();
    disk.start_minimized = !chosen.start_minimized;
    disk.add_target("external.exe");
    disk.targets_mut()[0].managed_muted = true;
    disk.polling_interval_ms = 4500;

    let mut store = ConfigStore::new(&chosen, LaunchOrigin::UnsavedSetup);
    assert!(store.awaiting_initial_load);
    let disk = store.merge_loaded_for_save(&chosen, disk, None).unwrap();
    assert_eq!(disk.language, chosen.language);
    assert_eq!(disk.start_minimized, chosen.start_minimized);
    assert!(disk.contains_normalized_target(("external.exe", None)));
    assert!(disk.has_mute_recovery());
    assert_eq!(disk.polling_interval_ms, 4500);
}

#[test]
fn pending_user_edits_rebase_on_each_new_disk_snapshot() {
    let base = config(&["game.exe"]);
    let mut store = confirmed_store(&base);
    store.pending = Some(ConfigSaveIntent::Settings);
    let mut local = base.clone();
    local.set_target_note_at(0, "my note");
    local.set_target_enabled_at(0, false);
    for interval in [500, 900] {
        let mut disk = base.clone();
        disk.polling_interval_ms = interval;
        disk.add_target("other.exe");
        store.accept_loaded(&local, &mut disk, None);
        assert!(store.persisted().targets[0].enabled);
        assert!(store.persisted().targets[0].note.is_none());
        assert_eq!(disk.targets[0].note.as_deref(), Some("my note"));
        assert!(!disk.targets[0].enabled);
        assert!(disk.contains_normalized_target(("other.exe", None)));
        assert_eq!(disk.polling_interval_ms, interval);
        local = disk;
    }
    let mut removed = AppConfig::default();
    store.accept_loaded(&local, &mut removed, None);
    assert!(!removed.contains_normalized_target(("game.exe", None)));
}

#[test]
fn initial_placement_fills_missing_settings_and_yields_to_external_geometry() {
    let initial = AppConfig::default();
    let mut local = initial.clone();
    let mut store = confirmed_store(&initial);
    let centered = WindowPosition::new(240, 120);
    let normal = WindowSize::new(600, 660);
    store.observe_window_placement(&mut local, centered, normal);

    let mut disk = initial;
    store.accept_loaded(&local, &mut disk, None);
    assert_eq!(disk.window_position, Some(centered));
    assert_eq!(disk.window_size, Some(normal));
    assert!(store.window_placement_dirty(&disk));
    local = disk;

    let specified = WindowPosition::new(40, 80);
    let larger = WindowSize::new(800, 880);
    let mut disk = store.persisted().clone();
    disk.window_position = Some(specified);
    disk.window_size = Some(larger);
    store.accept_loaded(&local, &mut disk, None);
    store.observe_window_placement(&mut disk, centered, normal);
    assert_eq!(disk.window_position, Some(specified));
    assert_eq!(disk.window_size, Some(larger));
    assert!(!store.window_placement_dirty(&disk));
}

#[test]
fn user_moves_and_resizes_preserve_independent_disk_changes() {
    let original = WindowPosition::new(100, 100);
    let moved = WindowPosition::new(300, 200);
    let normal = WindowSize::new(600, 660);
    let larger = WindowSize::new(800, 880);
    let initial = AppConfig {
        window_position: Some(original),
        window_size: Some(normal),
        ..AppConfig::default()
    };
    for pending in [None, Some(ConfigSaveIntent::Settings)] {
        for move_only in [true, false] {
            let mut store = confirmed_store(&initial);
            let mut local = initial.clone();
            store.observe_window_placement(&mut local, original, normal);
            store.pending = pending;
            let mut disk = initial.clone();
            disk.language = crate::i18n::Language::Ko;
            if move_only {
                store.observe_window_placement(&mut local, moved, normal);
                disk.window_size = Some(larger);
            } else {
                store.observe_window_placement(&mut local, original, larger);
                disk.window_position = Some(moved);
            }
            store.accept_loaded(&local, &mut disk, None);
            assert_eq!(disk.window_position, Some(moved));
            assert_eq!(disk.window_size, Some(larger));
            assert_eq!(disk.language, crate::i18n::Language::Ko);
            assert!(store.window_placement_dirty(&disk));
        }
    }
}

fn saved_store(config: &AppConfig) -> ConfigStore {
    let stamp = ConfigFileStamp::for_test(&serde_json::to_vec(config).unwrap());
    ConfigStore::new(
        config,
        LaunchOrigin::Confirmed(ConfigSourceStamp::Present(stamp)),
    )
}

#[test]
fn write_mode_matches_the_pending_change_contract() {
    let persisted = config(&["game.exe"]);
    let mut runtime_update = persisted.clone();
    runtime_update.targets_mut()[0].managed_muted = true;
    let mut settings_update = runtime_update.clone();
    settings_update.window_position = Some(WindowPosition::new(10, 20));

    use ConfigSaveIntent::{RuntimeMuteState, Settings};
    use ConfigWriteMode::{Full, MuteMarkersOnly};
    let mut store = saved_store(&persisted);
    assert_eq!(
        store.save_mode(&runtime_update, RuntimeMuteState),
        Ok(MuteMarkersOnly)
    );
    assert_eq!(store.save_mode(&runtime_update, Settings), Ok(Full));
    assert_eq!(
        store.save_mode(&settings_update, RuntimeMuteState),
        Ok(Full)
    );
    store.stamp = ConfigSourceStamp::Missing;
    assert_eq!(store.save_mode(&runtime_update, RuntimeMuteState), Ok(Full));
}

#[test]
fn changes_to_registration_details_require_durable_storage() {
    let base = config(&["game.exe"]);
    let store = saved_store(&base);
    let edits: [fn(&mut crate::config::TargetProcess); 5] = [
        |target| target.name = "other.exe".into(),
        |target| target.pid = Some(42),
        |target| target.note = Some("window".into()),
        |target| target.enabled = false,
        |target| target.display_order = Some(std::num::NonZeroU32::MIN),
    ];
    for edit in edits {
        let mut local = base.clone();
        local.targets_mut()[0].managed_muted = true;
        edit(&mut local.targets_mut()[0]);
        assert_eq!(
            store.save_mode(&local, ConfigSaveIntent::RuntimeMuteState),
            Ok(ConfigWriteMode::Full)
        );
    }
}

#[test]
fn committed_mute_markers_preserve_registration_details_and_skip_the_same_file() {
    let mut base = config(&["game.exe"]);
    base.set_target_note_at(0, "game note");
    let mut store = saved_store(&base);
    for muted in [true, false] {
        let mut local = base.clone();
        local.targets_mut()[0].managed_muted = muted;
        let intent = ConfigSaveIntent::RuntimeMuteState;
        store.pending = Some(intent);
        assert_eq!(
            store.save_mode(&local, intent),
            Ok(ConfigWriteMode::MuteMarkersOnly)
        );
        let stamp = ConfigFileStamp::for_test(&serde_json::to_vec(&local).unwrap());
        store.record_saved(&local, ConfigSourceStamp::Present(stamp.clone()));
        assert!(!store.reload_needed(Some(stamp)));
        assert_eq!(store.persisted(), &local);
    }
    let mut edited = base.clone();
    edited.set_target_note_at(0, "edited externally");
    assert_eq!(
        store.merge_loaded_for_save(&base, edited.clone(), None),
        Some(edited)
    );
}

#[test]
fn startup_skips_only_the_same_existing_file_after_a_confirmed_read() {
    let config = AppConfig::default();
    let stamp = ConfigFileStamp::for_test(b"{}");
    let store = ConfigStore::new(
        &config,
        LaunchOrigin::Confirmed(ConfigSourceStamp::Present(stamp.clone())),
    );
    assert!(!store.reload_needed(Some(stamp.clone())));
    let changed = ConfigFileStamp::for_test(b"{ }");
    assert!(store.reload_needed(Some(changed)));
    assert!(store.reload_needed(None));

    for origin in [
        LaunchOrigin::Confirmed(ConfigSourceStamp::Missing),
        LaunchOrigin::Confirmed(ConfigSourceStamp::Unknown),
        LaunchOrigin::WaitingForReadableFile,
    ] {
        let store = ConfigStore::new(&config, origin);
        assert!(store.reload_needed(Some(stamp.clone())));
        assert!(store.reload_needed(None));
    }
}

#[test]
fn rejected_contents_reuse_their_diagnostic_and_preserve_write_protection() {
    use std::{io::ErrorKind, rc::Rc};

    let mut store = confirmed_store(&AppConfig::default());
    let oversized = vec![b' '; 65_537];
    for (bytes, kind) in [
        (b"{".as_slice(), ErrorKind::InvalidData),
        (oversized.as_slice(), ErrorKind::FileTooLarge),
        (br#"{"version":9999}"#, ErrorKind::Unsupported),
    ] {
        let file = || Some(ConfigFileStamp::for_test(bytes));
        let ConfigReload::Failed(error) = store.decode_snapshot(file()) else {
            panic!("expected rejected settings");
        };
        assert_eq!(error.kind(), kind);
        assert!(matches!(store.decode_snapshot(file()),
            ConfigReload::Failed(cached) if Rc::ptr_eq(&cached, &error)));

        let mode = store.save_mode(&AppConfig::default(), ConfigSaveIntent::Settings);
        if kind == ErrorKind::InvalidData {
            assert_eq!(mode.unwrap(), ConfigWriteMode::Repair);
            let ConfigSourceStamp::Present(ref stamp) = store.stamp else {
                panic!()
            };
            assert_eq!(stamp.bytes(), Some(bytes));
        } else {
            assert_eq!(mode.unwrap_err(), StatusIssue::config_read_failure(&error));
        }
    }
    assert!(matches!(
        store.decode_snapshot(Some(ConfigFileStamp::for_test(b"{}"))),
        ConfigReload::Read(Some(_))
    ));
    assert!(store.rejected.is_none());
}
