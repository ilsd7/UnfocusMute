use super::*;
use crate::config::*;
use crate::fixtures::{config, raw_target};

fn normalized_targets(targets: impl IntoIterator<Item = TargetProcess>) -> Vec<TargetProcess> {
    let mut config = AppConfig {
        targets: targets.into_iter().collect::<Vec<_>>().into(),
        ..AppConfig::default()
    };
    config.deduplicate_targets();
    std::rc::Rc::unwrap_or_clone(config.targets)
}

#[cfg(windows)]
#[test]
fn stopping_checks_removed_and_disabled_registrations_in_their_original_order() {
    let mut previous = config(&["a.exe", "b.exe", "c.exe"]);
    previous.add_pid_target("a.exe", 2);
    previous.add_pid_target("a.exe", 4);
    previous.set_target_enabled_at(2, false);
    let mut current = previous.clone();
    current.remove_target_at(2); // 일시 중지 상태에서 삭제한 PID 4
    current.set_target_enabled_at(1, false);
    current.add_pid_target("a.exe", 1);
    for rows in previous
        .targets
        .windows(1)
        .chain([previous.targets.as_slice()])
    {
        let (removed, paused) = stopped_targets(rows, &current.targets);
        for (group, pid) in [(removed, 4), (paused, 2)] {
            assert!(group.iter().eq(rows.iter().filter(|r| r.pid == Some(pid))));
        }
    }
}

#[test]
fn a_keyboard_step_moves_the_selected_pid_once_or_leaves_the_order_untouched() {
    let mut config = AppConfig::default();
    for pid in [10, 20, 30] {
        config.add_pid_target("game.exe", pid);
    }
    assert!(config.step_target(("game.exe", Some(10)), false).is_none());
    assert!(config.step_target(("game.exe", Some(30)), true).is_none());
    assert!(!config.custom_target_order);

    config.add_pid_target("game.exe", 15);
    let selected = config
        .targets
        .search_target(("game.exe", Some(20)))
        .unwrap();
    for (down, expected_pids) in [(true, [10, 15, 30, 20]), (false, [10, 15, 20, 30])] {
        assert_eq!(
            config
                .step_target(("game.exe", Some(20)), down)
                .unwrap()
                .target
                .key(),
            ("game.exe", Some(20))
        );
        let pids = config
            .target_display_order()
            .into_iter()
            .map(|i| config.targets[i].pid.unwrap());
        assert!(pids.eq(expected_pids));
    }
    config.remove_target_at(selected);
    let before = config.clone();
    assert!(config.step_target(("game.exe", Some(20)), true).is_none());
    assert_eq!(config, before);
}

#[test]
fn add_and_remove_targets_are_case_insensitive() {
    let mut config = AppConfig::default();

    assert!(config.add_target("Game.EXE"));
    assert!(!config.add_target("game.exe"));
    assert_eq!(config.targets.len(), 1);
    assert!(config.remove_target_at(0));
    assert!(config.targets.is_empty());
}

#[test]
fn single_target_lookup_and_insert_keep_sorted_order() {
    let mut config = AppConfig::default();

    assert!(config.add_target("game.exe"));
    assert!(config.contains_normalized_target(("game.exe", None)));
    assert!(!config.contains_normalized_target(("chat.exe", None)));
    assert!(config.add_target("chat.exe"));

    assert_eq!(config.targets[0].name.as_ref(), "chat.exe");
    assert_eq!(config.targets[1].name.as_ref(), "game.exe");
}

#[test]
fn registration_and_loaded_settings_reject_the_same_invalid_targets() {
    let mut config = AppConfig::default();
    for (name, pid) in [
        ("game.exe", Some(0)),
        ("system", None),
        ("service", Some(42)),
        ("nul.exe", None),
    ] {
        let added = match pid {
            Some(pid) => config.add_pid_target(name, pid),
            None => config.add_target(name),
        };
        assert!(!added && config.targets.is_empty(), "{name}, {pid:?}");
        assert!(
            normalized_targets([TargetProcess {
                pid,
                ..raw_target(name)
            }])
            .is_empty()
        );
    }
}

#[test]
fn exe_and_pid_targets_can_coexist() {
    let mut config = AppConfig::default();

    assert!(config.add_target("browser.exe"));
    assert!(config.add_pid_target("browser.exe", 42));
    assert!(!config.add_pid_target("browser.exe", 42));
    assert!(config.contains_normalized_target(("browser.exe", None)));
    assert!(config.contains_normalized_target(("browser.exe", Some(42))));
    assert!(!config.contains_normalized_target(("browser.exe", Some(43))));
    assert_eq!(config.targets.len(), 2);
    assert!(config.remove_target_at(1));
    assert_eq!(config.targets.len(), 1);
}

#[test]
fn target_notes_are_trimmed_collapsed_and_limited() {
    let mut config = config(&["browser.exe"]);
    let long_note = format!("  main\t\0window\n{}  ", "가".repeat(MAX_TARGET_NOTE_CHARS));

    assert!(config.set_target_note_at(0, &long_note));
    let prefix = "main window ";
    let expected = format!(
        "{prefix}{}",
        "가".repeat(MAX_TARGET_NOTE_CHARS - prefix.len())
    );
    assert_eq!(config.targets[0].note.as_deref(), Some(expected.as_str()));
}

#[test]
fn empty_target_note_is_not_stored() {
    let mut config = config(&["browser.exe"]);

    assert!(!config.set_target_note_at(0, "  "));
    assert_eq!(config.targets[0].note, None);
    assert!(config.set_target_note_at(0, "game"));
    assert!(config.set_target_note_at(0, "  "));
    assert_eq!(config.targets[0].note, None);
}

#[test]
fn target_enabled_state_changes_only_when_needed() {
    let mut config = config(&["browser.exe"]);

    assert!(!config.set_target_enabled_at(0, true));
    assert!(config.targets[0].enabled);
    assert!(config.set_target_enabled_at(0, false));
    assert!(!config.targets[0].enabled);
    assert!(!config.set_target_enabled_at(0, false));
    assert!(!config.set_target_enabled_at(1, true));
}

#[test]
fn stored_targets_omit_defaults_and_round_trip_every_mute_and_enabled_state() {
    let config: AppConfig = serde_json::from_str(r#"{"targets":[{"name":"game.exe"}]}"#).unwrap();
    let mut target = config.targets[0].clone();
    assert!(target.enabled && !target.managed_muted);
    for enabled in [false, true] {
        for muted in [false, true] {
            target.enabled = enabled;
            target.managed_muted = muted;
            let value = serde_json::to_value(&target).unwrap();
            assert_eq!(
                value.get("enabled").and_then(|v| v.as_bool()),
                (!enabled).then_some(false)
            );
            assert_eq!(
                value.get("managed_muted").and_then(|v| v.as_bool()),
                muted.then_some(true)
            );
            assert_eq!(
                serde_json::from_value::<TargetProcess>(value).unwrap(),
                target
            );
        }
    }
}

#[test]
fn duplicate_registrations_merge_in_file_order_after_normalization() {
    for pid in [None, Some(42)] {
        let row = |name, note: Option<&str>, enabled, managed_muted| TargetProcess {
            pid,
            note: note.map(Into::into),
            enabled,
            managed_muted,
            ..raw_target(name)
        };
        for (first_name, later_name, first_note, later_note, expected_note) in [
            (r"C:\Games\Game.EXE", "game.exe", None, None, None),
            ("game.exe", "GAME.EXE", None, Some("main"), Some("main")),
            (
                "Game.EXE",
                "game.exe",
                Some("primary"),
                Some("duplicate"),
                Some("primary"),
            ),
        ] {
            let flags = [(false, false), (true, false), (false, true), (true, true)];
            for (first_enabled, later_enabled) in flags {
                for (first_muted, later_muted) in flags {
                    let first = row(first_name, first_note, first_enabled, first_muted);
                    let later = row(later_name, later_note, later_enabled, later_muted);
                    let expected = row(
                        "game.exe",
                        expected_note,
                        first_enabled || later_enabled,
                        first_muted || later_muted,
                    );
                    assert_eq!(normalized_targets([first, later]), [expected]);
                }
            }
        }
    }
}
