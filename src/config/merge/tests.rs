use super::*;
use crate::config::WindowSize;
use crate::fixtures::config;
use crate::i18n::Language;

struct ConcurrentEdits<'a> {
    base: &'a AppConfig,
    local: AppConfig,
    disk: AppConfig,
}

impl<'a> ConcurrentEdits<'a> {
    fn new(base: &'a AppConfig) -> Self {
        Self {
            base,
            local: base.clone(),
            disk: base.clone(),
        }
    }

    fn merge(&mut self, movement: Option<&TargetMove>) -> &AppConfig {
        merge_pending_config_changes(self.base, &self.local, &mut self.disk, movement);
        &self.disk
    }
}

#[test]
fn reorder_preserves_external_edits_and_additions() {
    let base = config(&["a.exe", "b.exe", "c.exe", "d.exe"]);
    for (source, destination, expected) in [(1, 0, [1, 0, 3, 2, 4]), (0, 3, [1, 3, 2, 0, 4])] {
        let mut edits = ConcurrentEdits::new(&base);
        let movement = edits.local.move_target_row(source, destination).unwrap();
        edits.disk.step_target(("d.exe", None), false).unwrap();
        edits.disk.set_target_enabled_at(1, false);
        edits.disk.add_target("e.exe");
        let disk = edits.merge(Some(&movement));
        assert_eq!(disk.target_display_order(), expected);
        assert!(!disk.targets[1].enabled);
    }
}

#[test]
fn a_new_unsaved_pid_keeps_its_position_when_settings_are_merged() {
    let mut base = config(&["a.exe", "b.exe"]);
    base.move_target_row(1, 0).unwrap();
    let mut edits = ConcurrentEdits::new(&base);
    edits.local.add_pid_target("b.exe", 42);
    let movement = edits.local.step_target(("b.exe", Some(42)), false).unwrap();
    edits.disk.theme = crate::config::ThemePreference::Light;
    let disk = edits.merge(Some(&movement));
    assert_eq!(disk.target_display_order(), [1, 2, 0]);
    assert_eq!(disk.theme, crate::config::ThemePreference::Light);
}

#[test]
fn reorder_rebases_by_identity_after_a_concurrent_removal() {
    let mut base = config(&["a.exe", "b.exe", "c.exe", "d.exe"]);
    base.move_target_row(3, 0).unwrap();
    let mut edits = ConcurrentEdits::new(&base);
    let movement = edits.local.move_target_row(2, 3).unwrap();
    edits.disk.remove_target_at(0); // b를 맨 뒤로 옮기는 사이 설정 파일에서 a 삭제
    let disk = edits.merge(Some(&movement));
    let order: Vec<_> = disk
        .target_display_order()
        .into_iter()
        .map(|i| disk.targets[i].name.as_ref())
        .collect();
    assert_eq!(order, ["d.exe", "c.exe", "b.exe"]);
}

#[test]
fn failed_move_rolls_back_only_order() {
    let stored = config(&["a.exe", "b.exe"]);
    let mut local = stored.clone();
    let movement = local.move_target_row(1, 0).unwrap();
    local.set_target_note_at(0, "independent");
    movement.roll_back(&mut local, &stored);
    assert_eq!(local.target_display_order(), stored.target_display_order());
    assert!(!local.custom_target_order);
    assert_eq!(local.targets[0].note.as_deref(), Some("independent"));

    let mut stored = local;
    stored.move_target_row(1, 0).unwrap();
    let mut pending = stored.clone();
    pending.add_target("z.exe");
    pending.add_target("m.exe");
    let original = pending.clone();
    pending
        .step_target(("m.exe", None), false)
        .unwrap()
        .roll_back(&mut pending, &stored);
    assert_eq!(pending, original);

    for target in stored.targets_mut() {
        target.display_order = std::num::NonZeroU32::new(u32::MAX);
    }
    assert_eq!(stored.target_display_order(), [0, 1]);
    let movement = pending.move_target_row(3, 0).unwrap();
    movement.roll_back(&mut pending, &stored);
    assert_eq!(pending.target_display_order(), [0, 1, 3, 2]); // 새 항목 z와 m은 추가한 순서 유지
}

#[test]
fn deleting_the_moved_target_keeps_the_external_order_and_sort_mode() {
    for already_custom in [false, true] {
        let mut base = config(&["a.exe", "b.exe", "c.exe", "d.exe", "e.exe"]);
        if already_custom {
            base.move_target_row(4, 0).unwrap();
        }
        let mut edits = ConcurrentEdits::new(&base);
        let movement = edits.local.step_target(("b.exe", None), false).unwrap();
        for reordered_on_disk in [false, true] {
            edits.disk.clone_from(&base);
            let removed = edits.disk.targets.search_target(("b.exe", None)).unwrap();
            edits.disk.remove_target_at(removed);
            if reordered_on_disk {
                edits.disk.step_target(("d.exe", None), false).unwrap();
            }
            let expected = edits.disk.clone();
            assert_eq!(edits.merge(Some(&movement)), &expected);
        }
    }
}

#[test]
fn local_notes_and_mute_state_survive_external_target_additions() {
    let base = config(&["game.exe"]);
    for change_note in [true, false] {
        let mut edits = ConcurrentEdits::new(&base);
        if change_note {
            assert!(edits.local.set_target_note_at(0, "local"));
        } else {
            edits.local.targets_mut()[0].managed_muted = true;
        }
        assert!(edits.disk.add_target("chat.exe"));
        let result = edits.merge(None);
        assert_eq!(result.targets.len(), 2);
        assert_eq!(result.targets[0].name.as_ref(), "chat.exe");
        let game = &result.targets[1];
        assert_eq!(game.name.as_ref(), "game.exe");
        assert_eq!(game.note.as_deref(), change_note.then_some("local"));
        assert_eq!(game.managed_muted, !change_note);
    }
}

#[test]
fn notes_enabled_state_and_runtime_ownership_merge_independently() {
    let mut base = config(&["game.exe"]);
    for (base_note, local_mute, external_mute) in [
        (None, false, true),
        (Some("base"), true, false),
        (Some("base"), false, false),
    ] {
        base.set_target_note_at(0, base_note.unwrap_or_default());
        let mut edits = ConcurrentEdits::new(&base);
        assert!(edits.local.set_target_note_at(0, "local"));
        edits.local.targets_mut()[0].managed_muted = local_mute;
        if external_mute {
            edits.disk.targets_mut()[0].managed_muted = true;
        } else {
            assert!(edits.disk.set_target_enabled_at(0, false));
        }
        let game = &edits.merge(None).targets[0];
        assert_eq!(game.note.as_deref(), Some("local"));
        assert_eq!(game.enabled, external_mute);
        assert_eq!(game.managed_muted, local_mute || external_mute);
    }
}

#[test]
fn concurrent_additions_merge_the_fields_set_on_each_side() {
    let base = AppConfig::default();
    let mut edits = ConcurrentEdits::new(&base);
    for side in [&mut edits.local, &mut edits.disk] {
        side.add_target("game.exe");
        side.add_pid_target("game.exe", 42);
    }
    edits.disk.set_target_note_at(0, "from disk");
    edits.disk.set_target_enabled_at(0, false);
    edits.local.targets_mut()[0].managed_muted = true;
    edits.local.set_target_note_at(1, "local PID");
    edits.disk.targets_mut()[1].managed_muted = true;
    let [app, pid] = edits.merge(None).targets.as_slice() else {
        panic!()
    };
    assert_eq!(app.note.as_deref(), Some("from disk"));
    assert!(!app.enabled && app.managed_muted);
    assert_eq!(pid.note.as_deref(), Some("local PID"));
    assert!(pid.enabled && pid.managed_muted);
}

#[test]
fn local_and_external_removals_survive_unrelated_changes() {
    let base = config(&["game.exe"]);
    let mut edits = ConcurrentEdits::new(&base);
    edits.local.targets_mut()[0].managed_muted = true;
    edits.disk.targets_mut().clear();
    assert!(edits.merge(None).targets.is_empty());
    let base = config(&["chat.exe", "game.exe"]);
    let mut edits = ConcurrentEdits::new(&base);
    assert!(edits.local.remove_target_at(1));
    assert!(edits.disk.add_target("music.exe"));
    let result = edits.merge(None);
    for (name, present) in [("chat.exe", true), ("game.exe", false), ("music.exe", true)] {
        assert_eq!(result.contains_normalized_target((name, None)), present);
    }
}

#[test]
fn geometry_and_language_merge_independently() {
    let size = Some(WindowSize::new(825, 875));
    let base = AppConfig::default();
    let mut edits = ConcurrentEdits::new(&base);
    edits.local.window_size = size;
    edits.disk.language = Language::Ko;
    let result = edits.merge(None);
    assert_eq!(result.window_size, size);
    assert_eq!(result.language, Language::Ko);
}
