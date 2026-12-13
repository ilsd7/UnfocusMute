mod commands;
mod drag;
mod heights;
mod model;
mod paint;
pub(super) mod selection;
mod viewport;
mod window;

pub(super) use commands::TargetContextMenuRequest;
pub(super) use model::{TARGET_NOTE_ROW_HEIGHT, TargetList};
pub(super) use viewport::Viewport;

use super::AppWindow;
use super::geometry::point_is_in_rect;
use super::prelude::*;
use super::win32::list_item_rect;
use crate::config::{AppConfig, TargetLookup, TargetProcess};
use crate::engine::TargetRules;

const MK_SHIFT: usize = 0x0004;
const MK_CONTROL: usize = 0x0008;

impl AppWindow {
    pub(super) fn refresh_targets(&mut self) {
        self.runtime
            .recovery
            .sync_registrations(&self.config.targets);
        self.runtime.rules = TargetRules::new(&self.config.targets);
        self.refresh_target_list();
        self.release_idle_audio();
        self.update_status();
    }

    pub(super) fn refresh_target_list(&mut self) {
        self.runtime
            .recovery
            .measure(&self.runtime.live, &self.config.targets);
        self.rebuild_target_list();
    }

    pub(super) fn prepare_first_display(&mut self) {
        if std::mem::take(&mut self.target_list.deferred) {
            self.rebuild_target_list();
        }
    }

    pub(super) fn rebuild_target_list(&mut self) {
        let list = &mut self.target_list;
        if list.deferred {
            return;
        }
        list.cancel_drag();
        viewport::update_view(list.hwnd, || list.refill(&self.config));
        list.sync_statuses(true, &self.runtime.recovery);
        let empty = self.config.targets.is_empty();
        win32::enable_control(list.hwnd, !empty);
        win32::show_control(list.empty_title, empty);
    }

    pub(super) fn refresh_live_mute_display(&mut self) {
        if !self.target_list.deferred
            && !self.runtime.live.ending()
            && self
                .target_list
                .sync_statuses(false, &self.runtime.recovery)
        {
            self.target_list.redraw();
            self.update_status();
        }
    }

    pub(super) fn selected_target(&self) -> Option<&TargetProcess> {
        let row = selection::single_selected_row(self.target_list.hwnd)?;
        self.config
            .targets
            .get(self.target_list.rows.get(row)?.index)
    }
}

// 메모 편집이나 연속 선택에서는 기존 위치를 먼저 확인하고, 다른 앱이면 키로 다시 찾음
fn locate(targets: &[TargetProcess], key: (&str, Option<u32>), expected: usize) -> Option<usize> {
    match targets.get(expected) {
        Some(target) if target.identity() == key => Some(expected),
        _ => targets.target_index(key),
    }
}

impl TargetList {
    pub(super) fn redraw(&self) {
        win32::invalidate_control(self.hwnd);
    }

    pub(super) fn select(&self, identity: (&str, Option<u32>)) {
        let row = self
            .rows
            .iter()
            .position(|r| self.targets[r.index].identity() == identity);
        selection::select_only(self.hwnd, row);
    }

    pub(super) fn clear_selection(&self) {
        selection::select_only(self.hwnd, None);
    }

    fn refill(&mut self, config: &AppConfig) {
        let list = self.hwnd;
        let target_index = |i: usize| {
            let old = self.rows.get(i)?.index;
            locate(&config.targets, self.targets[old].identity(), old)
        };
        let mut selected = vec![false; config.targets.len()];
        for index in selection::selected_rows(list).filter_map(target_index) {
            selected[index] = true;
        }
        let native_anchor = selection::anchor(list);
        let anchors = [
            selection::caret(list),
            native_anchor,
            usize::try_from(top_row(list)).ok(),
            self.view.bottom.get(),
        ]
        .map(|row| row.and_then(target_index));
        let changed = self.fill(config);
        self.view.bottom.set(None);
        selection::select_only(list, None);
        if !self.rows.is_empty() {
            unsafe { win32::send(list, LB_SETCARETINDEX, 0, 0) };
            set_top_row(list, 0);
        }
        let [caret, anchor, first_visible, bottom] = anchors.map(|anchor| {
            anchor.and_then(|index| self.rows.iter().position(|row| row.index == index))
        });
        self.sync_heights(changed);
        for (i, row) in self.rows.iter().enumerate() {
            if selected[row.index] {
                selection::mark(list, i, true);
            }
        }
        // LB_RESETCONTENT는 선택한 앱이 사라져도 Shift 선택의 기준 행 번호를 유지
        if let Some(row) = caret {
            selection::move_caret(list, row);
        } else if let Some(row) = native_anchor {
            selection::set_anchor(list, row);
        }
        if let Some(row) = anchor {
            selection::set_anchor(list, row);
        }
        if let Some(row) = bottom
            && let Some(client) = win32::client_rect(list)
        {
            // 메모나 표시 순서가 바뀌어도 같은 앱이 맨 아래에 오도록 새 행 높이로 계산
            let first = viewport::first_for_bottom(list, row, client.bottom);
            set_top_row(list, first);
            self.view.bottom.set(Some(row));
        } else if let Some(row) = first_visible {
            set_top_row(list, row);
        }
    }
}

pub(super) fn top_row(list: HWND) -> isize {
    unsafe { win32::send(list, LB_GETTOPINDEX, 0, 0).0 }
}

pub(super) fn set_top_row(list: HWND, row: usize) {
    unsafe { win32::send(list, LB_SETTOPINDEX, row, 0) };
}

pub(super) fn handle_menu_key(parent: HWND, list: HWND, msg: &MSG) -> bool {
    if msg.hwnd != list || msg.message != WM_KEYDOWN || msg.wParam.0 != usize::from(VK_RETURN.0) {
        return false;
    }
    if msg.lParam.0 & (1 << 30) == 0 && selection::count(list) != 0 {
        unsafe {
            win32::send(parent, WM_CONTEXTMENU, list.0 as usize, -1);
        }
    }
    true
}

pub(super) fn target_list_row_at_client_point(hwnd: HWND, point: POINT) -> Option<(usize, RECT)> {
    let index = win32::list_item_at(hwnd, super::geometry::point_lparam(point))?;
    let rect = list_item_rect(hwnd, index)?;
    point_is_in_rect(point, rect).then_some((index, rect))
}

#[cfg(test)]
pub(super) mod tests;
