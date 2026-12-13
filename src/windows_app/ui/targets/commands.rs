use super::super::Reload;
use super::super::geometry::{lparam_point, point};
use super::super::{
    AppWindow, TargetNoteDialogRequest, constants::*, popup_menu, status_text::pause_action, win32,
};
use super::{selection, target_list_row_at_client_point};
use crate::config::{AppConfig, TargetId, TargetLookup, TargetProcess, normalize_target_note};
use crate::i18n::Strings;
use std::rc::Rc;
use windows::Win32::Foundation::{HWND, LPARAM, POINT};
use windows::Win32::Graphics::Gdi::{ClientToScreen, ScreenToClient};

pub(in super::super) struct TargetContextMenuRequest {
    parent: HWND,
    anchor: POINT,
    from_keyboard: bool,
    enable_target: bool,
    strings: &'static Strings,
    targets: Vec<TargetId>,
}

impl TargetContextMenuRequest {
    pub(in super::super) fn show(&self) -> Option<i32> {
        use popup_menu::MenuItem::{Command, Separator};

        let strings = self.strings;
        let toggle = pause_action(strings, self.enable_target);
        popup_menu::show(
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
    ) -> Option<TargetNoteDialogRequest> {
        if app.runtime.live.ending() {
            return None;
        }
        app.reload_config(Reload::IfChanged);
        let targets: Vec<_> = self
            .targets
            .iter()
            .filter_map(|id| app.config.targets.find_target(id.key()).cloned())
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
                return Some(TargetNoteDialogRequest::new(app.dialog_owner(), targets));
            }
            _ => {}
        }
        None
    }
}

fn edit_targets(
    config: &mut AppConfig,
    targets: &[TargetProcess],
    edit: impl Fn(&mut AppConfig, usize) -> bool,
) -> bool {
    let mut changed = false;
    for target in targets {
        if let Some(index) = config.targets.target_index(target.identity()) {
            changed |= edit(config, index);
        }
    }
    changed
}

impl AppWindow {
    pub(in super::super) fn prepare_selected_target_note_dialog(
        &mut self,
    ) -> Option<TargetNoteDialogRequest> {
        self.reload_config(Reload::IfChanged);
        Some(TargetNoteDialogRequest::new(
            self.dialog_owner(),
            vec![self.selected_target()?.clone()],
        ))
    }

    pub(in super::super) fn save_target_note(
        &mut self,
        request: &TargetNoteDialogRequest,
        note: &str,
    ) -> Result<(), &'static str> {
        self.reload_config(Reload::IfChanged);
        let note = normalize_target_note(note).as_deref().map(Rc::from);
        if self.save_config_edit(|config| {
            edit_targets(config, &request.targets, |c, i| {
                c.set_normalized_note_at(i, &note)
            })
        }) {
            self.refresh_target_list();
            return Ok(());
        }
        let mut remaining = request
            .targets
            .iter()
            .filter_map(|t| self.config.targets.find_target(t.identity()))
            .peekable();
        (remaining.peek().is_some() && remaining.all(|t| t.note == note))
            .then_some(())
            .ok_or(request.owner.language.strings().config_save_failed())
    }

    fn remove_targets(&mut self, targets: &[TargetProcess]) {
        if self.config_store.awaiting_mute_records(targets)
            && (!self.config_store.can_repair_rejected_file() || !self.save_config())
        {
            return;
        }
        let row = selection::first_selected_row(self.controls.target_list);
        if self.config.remove_targets(targets) {
            self.restore_stopped_targets(targets);
            self.runtime
                .recovery
                .reload(&mut self.config, &self.runtime.live);
            self.save_config();
            self.refresh_targets();
            self.tick();
            if let Some((row, last)) = row.zip(self.target_list.rows.len().checked_sub(1)) {
                selection::select_only(self.controls.target_list, Some(row.min(last)));
            }
        }
    }

    pub(in super::super) fn prepare_target_context_menu(
        &mut self,
        lparam: LPARAM,
    ) -> Option<TargetContextMenuRequest> {
        let list = self.controls.target_list;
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
        let mut targets: Vec<_> = selection::selected_rows(list)
            .filter_map(|row| self.target_at_row(row).map(|(_, t)| t.owned_identity()))
            .collect();
        self.reload_config(Reload::IfChanged);
        let mut any_enabled = false;
        targets.retain(|id| {
            let Some(target) = self.config.targets.find_target(id.key()) else {
                return false;
            };
            any_enabled |= target.enabled;
            true
        });
        if targets.is_empty() {
            return None;
        }
        // 일괄 삭제와 복구는 등록 키 순서로 두 목록을 순회
        targets.sort_unstable_by(|a, b| a.key().cmp(&b.key()));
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
