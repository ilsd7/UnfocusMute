mod apps;
mod commands;
mod drag;
mod heights;
mod model;
mod paint;
mod scrollbar;
pub(super) mod selection;
mod viewport;
mod window;

pub(super) use commands::TargetContextMenuRequest;
#[cfg(test)]
pub(super) use model::TARGET_PLAIN_ROW_HEIGHT;
pub(super) use model::{TARGET_NAMED_ROW_HEIGHT, TargetList};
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
        if !empty && list.apps.needs_refresh() && !self.hwnd.is_invalid() {
            let _ = win32::post(self.hwnd, WM_REFRESH_TARGET_APPS);
        }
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
        let list = self.hwnd;
        // 가변 높이 목록은 선택 기준을 옮길 때 완전히 보이는 행도 스크롤할 수 있음
        let viewport = row.and_then(|row| {
            let rect = list_item_rect(list, row)?;
            let height = win32::client_rect(list)?.bottom;
            Some(if rect.top < 0 {
                (row, None)
            } else if rect.bottom > height {
                (viewport::first_for_bottom(list, row, height), Some(row))
            } else {
                (top_row(list).max(0) as usize, self.view.bottom.get())
            })
        });
        selection::select_only(list, row);
        if let Some((top, bottom)) = viewport {
            if top_row(list) != top as isize {
                set_top_row(list, top);
            }
            self.view.bottom.set(bottom);
        }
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
        let caret = selection::caret(list);
        let height = win32::client_rect(list).map_or(0, |r| r.bottom);
        // 앱 이름이 뒤늦게 표시돼 행이 커지면, 온전히 보이던 선택 행이 잘리지 않도록 보정
        // 사용자가 스크롤해서 화면 밖으로 보낸 행은 제외
        let keep_visible = caret.is_some_and(|i| {
            selection::selected(list, i)
                && list_item_rect(list, i).is_some_and(|r| r.top >= 0 && r.bottom <= height)
        });
        let top = top_row(list).max(0) as usize;
        let anchors = [
            caret.and_then(target_index),
            native_anchor.and_then(target_index),
            // 첫 행도 삭제됐다면 기존 표시 순서에서 다음으로 남은 앱을 찾음
            (top..self.rows.len()).find_map(target_index),
            self.view.bottom.get().and_then(target_index),
        ];
        let changed = self.fill(config);
        self.view.bottom.set(None);
        selection::select_only(list, None);
        let Some(last) = self.rows.len().checked_sub(1) else {
            return;
        };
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
        unsafe { win32::send(list, LB_SETCARETINDEX, caret.unwrap_or_default(), 0) };
        if let Some(row) = anchor.or(caret).or(native_anchor) {
            selection::set_anchor(list, row);
        }
        let first = first_visible.unwrap_or(top.min(last));
        if let Some(row) = bottom.or(caret.filter(|_| keep_visible))
            && height > 0
        {
            let start = viewport::first_for_bottom(list, row, height);
            // 하단에 맞춰 둔 행은 메모나 순서가 바뀌어도 같은 위치에 유지
            if bottom.is_some() || start > first {
                set_top_row(list, start);
                self.view.bottom.set(Some(row));
                return;
            }
        }
        set_top_row(list, first);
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
