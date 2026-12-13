mod commands;
pub(super) mod selection;

pub(super) use commands::TargetContextMenuRequest;

use super::constants::WM_REFRESH_TARGET_SCROLL;
use super::geometry::{lparam_point, point_is_in_rect};
use super::target_model::target_status_text;
use super::win32::{NativeItems, list_item_rect};
use super::{AppWindow, target_drag::DragInput, target_scroll, win32, window_proc::WindowState};
use crate::config::{TargetLookup, TargetProcess};
use crate::engine::TargetRules;
use std::{cell::Cell, collections::HashSet};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::UI::Input::KeyboardAndMouse::VK_RETURN;
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetParent, IsChild, LB_GETITEMRECT, LB_GETTOPINDEX, LB_ITEMFROMPOINT, LB_RESETCONTENT,
    LB_SETCARETINDEX, LB_SETITEMHEIGHT, LB_SETTOPINDEX, MSG, WM_CHAR, WM_CONTEXTMENU,
    WM_ERASEBKGND, WM_KEYDOWN, WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_MOUSEWHEEL,
    WM_NCDESTROY, WM_PAINT, WM_PRINTCLIENT, WM_RBUTTONDOWN, WM_SETFOCUS, WM_SIZE, WM_VSCROLL,
};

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

    pub(super) fn rebuild_target_list(&mut self) {
        self.cancel_target_drag();
        let list = self.controls.target_list;
        target_scroll::update_view(list, || self.refill_target_rows(list));
        self.refresh_target_mute_status(true);
        self.refresh_target_empty_state();
        self.update_register_button();
    }

    fn refill_target_rows(&mut self, list: HWND) {
        let model = &mut self.target_list;
        let identity = |i: usize| model.rows.get(i).map(|row| row.identity().to_owned());
        let selected: HashSet<_> = selection::selected_rows(list)
            .filter_map(identity)
            .collect();
        let anchors = [
            selection::caret(list),
            selection::anchor(list),
            usize::try_from(top_row(list)).ok(),
            model.bottom_row.get(),
        ]
        .map(|index| index.and_then(identity));
        model.clear_descriptions(list);
        model.fill(NativeItems::List(list), &self.config);
        let [caret, anchor, first_visible, bottom] = anchors.map(|anchor| {
            anchor.and_then(|identity| model.rows.iter().position(|row| row.identity() == identity))
        });
        self.sync_target_row_heights(0..self.target_list.rows.len());
        for (i, row) in self.target_list.rows.iter().enumerate() {
            if selected.contains(row.identity()) {
                selection::mark(list, i, true);
            }
        }
        if let Some(row) = caret {
            selection::move_caret(list, row);
        }
        if let Some(row) = anchor {
            selection::set_anchor(list, row);
        }
        if let Some(row) = bottom
            && let Some(client) = win32::client_rect(list)
        {
            // 메모나 표시 순서가 바뀌어도 같은 앱이 맨 아래에 오도록 새 행 높이로 계산
            let first = target_scroll::first_for_bottom(list, row, client.bottom);
            set_top_row(list, first);
            self.target_list.bottom_row.set(Some(row));
        } else if let Some(row) = first_visible {
            set_top_row(list, row);
        }
    }

    pub(super) fn refresh_target_empty_state(&self) {
        let show_empty = self.config.targets.is_empty();
        win32::enable_control(self.controls.target_list, !show_empty);
        win32::show_control(self.controls.target_empty_title, show_empty);
    }

    pub(super) fn refresh_live_mute_display(&mut self) {
        if !self.runtime.live.ending() && self.refresh_target_mute_status(false) {
            self.redraw_target_list();
            self.update_status();
        }
    }

    fn refresh_target_mute_status(&mut self, rebuilt: bool) -> bool {
        self.target_list.sync_statuses(
            self.controls.target_list,
            rebuilt,
            &self.runtime.recovery,
            |index, muted| target_status_text(&self.config.targets[index], muted, self.strings),
        )
    }

    pub(super) fn redraw_target_list(&self) {
        win32::invalidate_control(self.controls.target_list);
    }

    pub(super) fn select_target_by_identity(&self, identity: (&str, Option<u32>)) {
        let row = self
            .config
            .targets
            .target_index(identity)
            .and_then(|index| {
                self.target_list
                    .rows
                    .iter()
                    .position(|row| row.index == index)
            });
        selection::select_only(self.controls.target_list, row);
    }

    pub(super) fn selected_target(&self) -> Option<&TargetProcess> {
        let row = selection::single_selected_row(self.controls.target_list)?;
        self.target_at_row(row).map(|(_, target)| target)
    }

    pub(super) fn clear_target_selection(&self) {
        selection::select_only(self.controls.target_list, None);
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

thread_local! {
    static MOUSE_FOCUS: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
}

pub(super) fn focus_clicked_row(list: HWND, row: Option<usize>) {
    focus_list(list);
    selection::select_only(list, row);
}

fn focus_list(list: HWND) {
    if !unsafe { windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(list) }.as_bool() {
        return;
    }
    // 클릭한 행을 고르기 전에 WM_SETFOCUS가 이전 행을 다시 선택하지 않게 함
    let previous = MOUSE_FOCUS.replace(list);
    win32::focus(list);
    MOUSE_FOCUS.set(previous);
}

fn read_row_rect(list: HWND, row: usize, offset: i32, rect: &mut RECT) -> LRESULT {
    let bounds = LPARAM(std::ptr::from_mut(rect) as isize);
    let result = unsafe { DefSubclassProc(list, LB_GETITEMRECT, WPARAM(row), bounds) };
    if result.0 >= 0 {
        rect.top += offset;
        rect.bottom += offset;
    }
    result
}

pub(super) fn displayed_row_rect(list: HWND, row: usize, offset: i32) -> Option<RECT> {
    let mut rect = RECT::default();
    (read_row_rect(list, row, offset, &mut rect).0 >= 0).then_some(rect)
}

fn bottom_gap(list: HWND, top: isize, anchor: Option<usize>) -> i32 {
    if top <= 0 {
        return 0;
    }
    let height = win32::client_rect(list).map_or(0, |r| r.bottom);
    let end = anchor.unwrap_or_else(|| NativeItems::List(list).count().saturating_sub(1));
    // 각 행의 높이를 1픽셀로 잡아도 화면을 채우면 하단 여백은 0
    if end < top as usize || end - top as usize >= height as usize {
        return 0;
    }
    displayed_row_rect(list, end, 0).map_or(0, |last| (height - last.bottom).max(0))
}

fn target_click(
    state: &WindowState,
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    mut lparam: LPARAM,
) -> Option<LPARAM> {
    let borrow_app = || state.app.try_borrow_mut().ok();
    let mut point = lparam_point(lparam);
    let hit = target_list_row_at_client_point(hwnd, point);
    if message == WM_RBUTTONDOWN {
        if let Some(mut app) = borrow_app() {
            app.cancel_target_drag();
        }
        if let Some((row, _)) = hit {
            focus_list(hwnd);
            if !selection::selected(hwnd, row) {
                selection::select_only(hwnd, Some(row));
            }
        }
        return None;
    }
    let Some((row, _)) = hit else {
        if !borrow_app().is_some_and(|app| app.dismiss_open_process_results()) {
            focus_clicked_row(hwnd, None);
        }
        return None;
    };
    let ctrl = wparam.0 & MK_CONTROL != 0;
    let shift = wparam.0 & MK_SHIFT != 0;
    if ctrl || shift {
        focus_list(hwnd);
        let top = top_row(hwnd);
        let bottom = state.target_bottom_row.get();
        target_scroll::update_view(hwnd, || {
            if shift {
                selection::extend_to(hwnd, row, ctrl);
            } else {
                selection::mark(hwnd, row, !selection::selected(hwnd, row));
                selection::move_caret(hwnd, row);
            }
            if top != top_row(hwnd) {
                set_top_row(hwnd, top as usize);
            }
            state.target_bottom_row.set(bottom);
        });
        return None;
    }
    if message == WM_LBUTTONDOWN
        && borrow_app().is_some_and(|mut app| app.begin_target_drag(hwnd, row, point))
    {
        return None;
    }
    // 기본 목록은 행 단위로 스크롤하므로 하단에 맞춰 그린 행을 클릭하면 원래 좌표로 변환
    if bottom_gap(hwnd, top_row(hwnd), state.target_bottom_row.get()) > 0 {
        focus_clicked_row(hwnd, Some(row));
        if let Some(rect) = displayed_row_rect(hwnd, row, 0) {
            point.y = (rect.top + rect.bottom) / 2;
            lparam = super::geometry::point_lparam(point);
        }
    }
    Some(lparam)
}

pub(super) unsafe extern "system" fn target_list_subclass_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    mut lparam: LPARAM,
    subclass_id: usize,
    ref_data: usize,
) -> LRESULT {
    let Some(state) = (unsafe { (ref_data as *const WindowState).as_ref() }) else {
        return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    };

    let gap = |top| bottom_gap(hwnd, top, state.target_bottom_row.get());
    if let Some(input) = DragInput::from_message(message, wparam, lparam)
        && state
            .app
            .try_borrow_mut()
            .is_ok_and(|mut app| app.handle_target_drag(hwnd, input))
    {
        return LRESULT(0);
    }
    match message {
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN => {
            let Some(native) = target_click(state, hwnd, message, wparam, lparam) else {
                return LRESULT(0);
            };
            lparam = native;
        }
        WM_MOUSEWHEEL => {
            target_scroll::scroll_wheel(
                hwnd,
                wparam,
                &state.target_wheel_remainder,
                &state.target_bottom_row,
            );
            return LRESULT(0);
        }
        WM_KEYDOWN | WM_CHAR => selection::prepare_navigation(hwnd, message, wparam),
        LB_SETCARETINDEX
            if wparam.0 != usize::MAX
                && let Some(rect) = list_item_rect(hwnd, wparam.0)
                && let Some(client) = win32::client_rect(hwnd) =>
        {
            if rect.top < 0 {
                state.target_bottom_row.set(None);
            } else if rect.bottom > client.bottom {
                state.target_bottom_row.set(Some(wparam.0));
            }
        }
        WM_SIZE | LB_RESETCONTENT | LB_SETITEMHEIGHT => {
            state.target_bottom_row.set(None);
        }
        LB_GETITEMRECT if let Some(out) = unsafe { (lparam.0 as *mut RECT).as_mut() } => {
            return read_row_rect(hwnd, wparam.0, gap(top_row(hwnd)), out);
        }
        LB_ITEMFROMPOINT => {
            let mut point = lparam_point(lparam);
            let top = top_row(hwnd);
            let gap = gap(top);
            if gap > 0 && win32::client_rect(hwnd).is_some_and(|r| point_is_in_rect(point, r)) {
                if point.y < gap {
                    return LRESULT((top - 1) & 0xffff);
                }
                point.y -= gap;
                return unsafe {
                    DefSubclassProc(hwnd, message, wparam, super::geometry::point_lparam(point))
                };
            }
        }
        WM_PAINT | WM_PRINTCLIENT if let Ok(app) = state.app.try_borrow() => {
            let top = top_row(hwnd);
            let gap = gap(top);
            let paint = |dc| app.paint_target_list(hwnd, dc, top.max(0) as usize, gap);
            if message == WM_PAINT {
                win32::with_paint(hwnd, paint);
                target_scroll::after_message(hwnd, message, wparam);
            } else {
                paint(HDC(wparam.0 as _));
            }
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_REFRESH_TARGET_SCROLL => {
            target_scroll::refresh_frame(hwnd);
            return LRESULT(0);
        }
        WM_NCDESTROY => {
            win32::clear_accessible_text(hwnd);
            target_scroll::after_message(hwnd, message, wparam);
            unsafe {
                let _ = RemoveWindowSubclass(hwnd, Some(target_list_subclass_proc), subclass_id);
                return DefSubclassProc(hwnd, message, wparam, lparam);
            }
        }
        _ => {}
    }

    let scroll = match message {
        WM_KEYDOWN | WM_CHAR | WM_VSCROLL | LB_SETTOPINDEX => state.target_bottom_row.get(),
        _ => None,
    }
    .map(|end| (end, top_row(hwnd), selection::caret(hwnd)));
    let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    if let Some((end, before, caret)) = scroll
        && (before != top_row(hwnd)
            || selection::caret(hwnd).is_some_and(|i| Some(i) != caret && i > end))
    {
        state.target_bottom_row.set(None);
    }
    if message == WM_SETFOCUS && MOUSE_FOCUS.get() != hwnd && selection::count(hwnd) == 0 {
        selection::select_only(hwnd, selection::caret(hwnd));
    } else if message == WM_KILLFOCUS
        && let Ok(parent) = unsafe { GetParent(hwnd) }
        && unsafe { IsChild(parent, HWND(wparam.0 as _)).as_bool() }
    {
        selection::select_only(hwnd, None);
    }
    target_scroll::after_message(hwnd, message, wparam);
    result
}

#[cfg(test)]
pub(super) mod tests;
