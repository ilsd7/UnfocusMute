use super::super::Reload;
use super::super::geometry::lparam_point;
use super::super::prelude::*;
use super::super::{AppWindow, popup_menu, status::pause_action};
use super::{selection, target_list_row_at_client_point};
use crate::config::{AppConfig, TargetLookup, TargetProcess, normalize_target_note};
use crate::i18n::Strings;
use std::rc::Rc;

pub(in super::super) struct TargetContextMenuRequest {
    parent: HWND,
    anchor: POINT,
    from_keyboard: bool,
    enable_target: bool,
    strings: &'static Strings,
    targets: Rc<Vec<TargetProcess>>,
    selected: Vec<usize>,
}

impl TargetContextMenuRequest {
    pub(in super::super) fn show(&self) -> Option<i32> {
        use popup_menu::MenuItem::{Command, Separator};

        let strings = self.strings;
        let toggle = pause_action(strings, self.enable_target);
        popup_menu::Menu::Targets.show(
            self.parent,
            self.anchor,
            self.from_keyboard,
            &[
                Command(ID_TARGET_CONTEXT_TOGGLE_ENABLED, toggle),
                Command(ID_TARGET_CONTEXT_EDIT_NOTE, strings.target_edit_note()),
                Separator,
                Command(ID_REMOVE, strings.remove_selected()),
            ],
        )
    }

    pub(in super::super) fn apply(
        &self,
        app: &mut AppWindow,
        id: i32,
    ) -> Option<Vec<TargetProcess>> {
        if app.runtime.live.ending() {
            return None;
        }
        app.reload_config(Reload::IfChanged);
        let targets: Vec<_> = self
            .selected
            .iter()
            .filter_map(|&i| selected_target(&app.config, &self.targets, i))
            .cloned()
            .collect();
        if targets.is_empty() {
            return None;
        }
        match id {
            ID_REMOVE => app.remove_targets(&targets),
            ID_TARGET_CONTEXT_TOGGLE_ENABLED => {
                if app.save_config_edit(|config| {
                    edit_targets(config, &targets, |c, i| {
                        c.set_target_enabled_at(i, self.enable_target)
                    })
                }) {
                    if !self.enable_target {
                        app.restore_stopped_targets(&targets);
                    }
                    app.refresh_targets();
                    app.tick();
                }
            }
            ID_TARGET_CONTEXT_EDIT_NOTE => {
                return Some(targets);
            }
            _ => {}
        }
        None
    }
}

fn selected_target<'a>(
    config: &'a AppConfig,
    previous: &[TargetProcess],
    index: usize,
) -> Option<&'a TargetProcess> {
    let i = super::locate(&config.targets, previous[index].identity(), index)?;
    Some(&config.targets[i])
}

fn edit_targets(
    config: &mut AppConfig,
    targets: &[TargetProcess],
    edit: impl Fn(&mut AppConfig, usize) -> bool,
) -> bool {
    let mut next = 0;
    let mut changed = false;
    for target in targets {
        if let Some(i) = super::locate(&config.targets, target.identity(), next) {
            changed |= edit(config, i);
            next = i + 1;
        }
    }
    changed
}

impl AppWindow {
    pub(in super::super) fn save_target_note(
        &mut self,
        targets: &[TargetProcess],
        note: &str,
    ) -> bool {
        self.reload_config(Reload::IfChanged);
        let note = normalize_target_note(note).as_deref().map(Rc::from);
        if self.save_config_edit(|config| {
            edit_targets(config, targets, |c, i| c.set_normalized_note_at(i, &note))
        }) {
            self.refresh_target_list();
            return true;
        }
        let mut remaining = targets
            .iter()
            .filter_map(|t| self.config.targets.find_target(t.identity()))
            .peekable();
        remaining.peek().is_some() && remaining.all(|t| t.note == note)
    }

    fn remove_targets(&mut self, targets: &[TargetProcess]) {
        if self.config_store.awaiting_mute_records(targets)
            && (!self.config_store.can_repair_rejected_file() || !self.save_config())
        {
            return;
        }
        let row = selection::first_selected_row(self.target_list.hwnd);
        if self.config.remove_targets(targets) {
            self.restore_stopped_targets(targets);
            self.runtime
                .recovery
                .reload(&mut self.config, &self.runtime.live);
            self.save_config();
            self.refresh_targets();
            self.tick();
            if let Some((row, last)) = row.zip(self.target_list.rows.len().checked_sub(1)) {
                selection::select_only(self.target_list.hwnd, Some(row.min(last)));
            }
        }
    }

    pub(in super::super) fn prepare_target_context_menu(
        &mut self,
        lparam: LPARAM,
    ) -> Option<TargetContextMenuRequest> {
        let list = self.target_list.hwnd;
        let from_keyboard = lparam.0 == -1;
        let screen_point = lparam_point(lparam);
        if !from_keyboard {
            let mut point = screen_point;
            if !unsafe { ScreenToClient(list, &mut point).as_bool() } {
                return None;
            }
            let (row, _) = target_list_row_at_client_point(list, point)?;
            if !selection::selected(list, row) {
                selection::select_only(list, Some(row));
            }
        }
        // 메뉴가 열려 있는 동안 순서나 등록 내용이 바뀌어도 같은 파일명과 PID에만 적용
        let targets = self.target_list.targets.clone();
        let mut selected: Vec<_> = selection::selected_rows(list)
            .filter_map(|row| self.target_list.rows.get(row).map(|r| r.index))
            .collect();
        // 설정 인덱스는 이미 파일명과 PID 순서
        selected.sort_unstable();
        self.reload_config(Reload::IfChanged);
        let mut any_enabled = false;
        selected.retain(|&i| {
            let Some(target) = selected_target(&self.config, &targets, i) else {
                return false;
            };
            any_enabled |= target.enabled;
            true
        });
        if selected.is_empty() {
            return None;
        }
        let anchor = if from_keyboard {
            keyboard_menu_anchor(list)?
        } else {
            screen_point
        };
        Some(TargetContextMenuRequest {
            parent: self.hwnd,
            anchor,
            from_keyboard,
            enable_target: !any_enabled,
            strings: self.strings,
            targets,
            selected,
        })
    }
}

fn keyboard_menu_anchor(list: HWND) -> Option<POINT> {
    let index = selection::nearest_selected_row(list, selection::caret(list)?, false)?;
    let row = win32::list_item_rect(list, index)?;
    let client = win32::client_rect(list)?;
    let mut anchor = point(
        row.left + super::super::theme::px(16),
        (row.bottom.min(client.bottom) - 1).max(client.top),
    );
    unsafe { ClientToScreen(list, &mut anchor) }
        .as_bool()
        .then_some(anchor)
}

#[cfg(test)]
#[test]
fn selection_follows_names_and_pids_across_insertions_and_removals() {
    let mut config = crate::fixtures::config(&["b.exe", "c.exe", "d.exe"]);
    config.add_pid_target("b.exe", 8);
    let selected = config.targets.clone();
    config.add_target("a.exe");
    config.remove_target_at(3);
    config.add_pid_target("b.exe", 4);
    let disable = |config: &mut AppConfig, i| config.set_target_enabled_at(i, false);
    assert!(edit_targets(&mut config, &selected, disable));
    assert!(!edit_targets(&mut config, &selected, disable));
    let enabled: Vec<_> = config
        .targets
        .iter()
        .filter(|t| t.enabled)
        .map(TargetProcess::identity)
        .collect();
    assert_eq!(enabled, [("a.exe", None), ("b.exe", Some(4))]);
}
