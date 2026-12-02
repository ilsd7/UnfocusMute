use super::*;

#[test]
fn new_and_legacy_configs_keep_their_defaults() {
    let defaults = AppConfig::default();
    assert!(!defaults.launch_on_startup);
    assert!(defaults.start_minimized && defaults.hide_to_tray_on_close);
    assert_eq!(defaults.language, Language::En);
    assert_eq!(defaults.theme, ThemePreference::System);
    for version in [3, 4, 7] {
        let config: AppConfig =
            serde_json::from_value(serde_json::json!({"version":version})).unwrap();
        assert!(config.hide_to_tray_on_close);
        assert_eq!(config.theme, ThemePreference::System);
        assert!(config.window_size.is_none());
    }
}

#[test]
fn retired_restore_on_exit_setting_is_ignored() {
    let mut config: AppConfig =
        serde_json::from_str(r#"{"version":7,"restore_muted_on_exit":false}"#).unwrap();
    config.sanitize();
    assert_eq!(config, AppConfig::default());
    assert!(
        !serde_json::to_string(&config)
            .unwrap()
            .contains("restore_muted_on_exit")
    );
}

#[test]
fn theme_preference_uses_stable_config_names() {
    for (theme, name) in [
        (ThemePreference::System, "system"),
        (ThemePreference::Dark, "dark"),
    ] {
        assert_eq!(serde_json::to_value(theme).unwrap(), name);
    }
}

#[test]
fn sanitize_keeps_supported_polling_intervals_within_bounds() {
    for (interval, expected) in [
        (1, MIN_POLLING_INTERVAL_MS),
        (350, 350),
        (5_000, 5_000),
        (u64::MAX, MAX_POLLING_INTERVAL_MS),
    ] {
        let mut config = AppConfig {
            polling_interval_ms: interval,
            ..Default::default()
        };
        config.sanitize();
        assert_eq!(config.polling_interval_ms, expected);
    }
}

#[test]
fn sanitize_discards_non_positive_window_sizes() {
    let mut config = AppConfig {
        window_size: Some(WindowSize::new(660, 0)),
        ..Default::default()
    };
    config.sanitize();
    assert_eq!(config.window_size, None);
}

#[test]
fn mute_markers_follow_current_sessions() {
    let mut config = crate::fixtures::config(&["game.exe", "voice.exe"]);
    config.targets_mut()[0].managed_muted = true;
    let only_voice_is_muted = |i| i == 1;
    assert!(config.set_mute_markers(only_voice_is_muted));
    assert!(!config.targets[0].managed_muted && config.targets[1].managed_muted);

    let saved = config.clone();
    assert!(!config.set_mute_markers(only_voice_is_muted));
    assert!(Rc::ptr_eq(&config.targets, &saved.targets));
}
