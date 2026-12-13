use super::super::prelude::*;
use super::{
    KeyboardHighlight, MAX_POPUP_ROWS, ProcessRows, RowChange, SearchPicker,
    animation_setting_enabled, reveal::Reveal,
};
use crate::windows_app::ui::popup_list::{self, PopupKind, RowImages};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

#[derive(Clone, Copy)]
pub(super) struct PopupLayout {
    pub(super) bounds: RECT,
    pub(super) opens_upward: bool,
}

pub(super) struct ResultsList {
    pub(super) hwnd: HWND,
    pub(super) images: RefCell<Option<Rc<RowImages>>>,
    reveal: Reveal,
    row_height: Cell<i32>,
    open_pending: Cell<bool>,
}

impl ResultsList {
    pub(super) fn items(&self) -> NativeItems {
        NativeItems::List(self.hwnd)
    }

    pub(super) fn create(controls: ControlParent, toggle: HWND) -> Result<Self> {
        let hwnd = controls
            .popup(
                win32::LIST,
                None,
                WS_BORDER
                    | WS_VSCROLL
                    | WINDOW_STYLE(
                        (LBS_NOTIFY | LBS_OWNERDRAWFIXED | LBS_HASSTRINGS | LBS_NOINTEGRALHEIGHT)
                            as u32,
                    ),
                [0, 0, 1, 1],
            )
            .context("create process search results popup")?;
        popup_list::install(hwnd, toggle, PopupKind::SearchResults)?;
        Ok(Self::new(hwnd))
    }

    pub(super) fn new(hwnd: HWND) -> Self {
        Self {
            hwnd,
            images: RefCell::default(),
            reveal: Reveal::default(),
            row_height: Cell::new(26),
            open_pending: Cell::default(),
        }
    }

    pub(super) fn visible(&self) -> bool {
        unsafe { IsWindowVisible(self.hwnd).as_bool() }
    }

    fn position(&self, layout: PopupLayout, already_visible: bool) -> bool {
        let hwnd = self.hwnd;
        if already_visible && win32::window_rect(hwnd) == Some(layout.bounds) {
            return true;
        }
        let bounds = layout.bounds;
        self.reveal.finish(hwnd, already_visible);
        super::super::geometry::position_pixels(
            hwnd,
            super::super::geometry::pixel_bounds(bounds),
            Some(HWND_TOP),
            SWP_NOOWNERZORDER,
        )
        .is_ok()
    }
}

pub(super) fn popup_layout(
    frame: RECT,
    work_area: RECT,
    row_height: i32,
    row_count: usize,
) -> Option<PopupLayout> {
    let (work_width, work_height) = rect_size(work_area);
    if work_width <= 0 || work_height <= 0 || row_height <= 0 || row_count == 0 {
        return None;
    }

    let width = rect_size(frame).0.clamp(1, work_width);
    let x = frame
        .left
        .clamp(work_area.left, work_area.right.saturating_sub(width));
    let desired_height = row_height
        .saturating_mul(i32::try_from(row_count).unwrap_or(i32::MAX))
        .saturating_add(px(2));

    let below_anchor = frame.bottom.clamp(work_area.top, work_area.bottom);
    let above_anchor = frame.top.clamp(work_area.top, work_area.bottom);
    let available_below = work_area.bottom.saturating_sub(below_anchor);
    let available_above = above_anchor.saturating_sub(work_area.top);
    let opens_upward = available_below < desired_height && available_above > available_below;
    let (anchor, available_height) = if opens_upward {
        (above_anchor, available_above)
    } else {
        (below_anchor, available_below)
    };
    if available_height <= 0 {
        return None;
    }

    let height = desired_height.min(available_height).max(1);
    let y = anchor.saturating_sub(if opens_upward { height } else { 0 });
    Some(PopupLayout {
        bounds: edges(x, y, x + width, y + height),
        opens_upward,
    })
}

impl SearchPicker {
    pub(super) fn replace_results(
        &self,
        results: &ProcessRows,
        change: RowChange,
        selected: Option<usize>,
    ) {
        let list = &self.results;
        let count = results.len();
        if count == 0 {
            self.hide_popup(None);
        }
        // 숨겨진 LISTBOX에 WM_SETREDRAW(TRUE)를 보내면 창이 다시 나타날 수 있음
        let visible = count != 0 && list.visible();
        if visible {
            unsafe { win32::send(list.hwnd, WM_SETREDRAW, 0, 0) };
        }
        let items = list.items();
        let mut insert = |i, at| {
            let Some(row) = results.at(i) else {
                return false;
            };
            if items.insert(at, row.label) != Some(i) {
                return false;
            }
            if let Some(count) = row.grouped_count() {
                unsafe { win32::send(list.hwnd, LB_SETITEMDATA, i, count as isize) };
            }
            true
        };
        if items.patch(change, count, &mut insert) {
            // 일부 행만 바꾸면 이전 선택과 스크롤 위치가 남아 키보드 탐색이 중간에서 시작될 수 있음
            items.select(None);
            unsafe {
                win32::send(list.hwnd, LB_SETCARETINDEX, 0, 0);
                win32::send(list.hwnd, LB_SETTOPINDEX, 0, 0);
            }
        } else {
            // 삽입 실패 시 선택한 행과 PID가 어긋나지 않도록 성공한 앞부분만 표시
            items.reset_with_capacity(count, 0);
            for i in 0..count {
                if !insert(i, None) {
                    break;
                }
            }
        }
        if selected.is_some() {
            items.select(selected);
        }
        if visible {
            unsafe { win32::send(list.hwnd, WM_SETREDRAW, 1, 0) };
            match items.count() {
                0 => self.hide_popup(None),
                remaining => self.refresh_popup(remaining),
            }
        }
    }

    pub(in super::super) fn selected_result_index(&self) -> Option<usize> {
        self.results.items().selected()
    }

    pub(in super::super) fn handles_row_key(&self, key: VIRTUAL_KEY, hwnd: HWND) -> bool {
        match key {
            VK_DOWN => true,
            VK_UP | VK_PRIOR | VK_NEXT => self.open_or_pending(),
            VK_HOME | VK_END => self.is_browsing_results(hwnd),
            _ => false,
        }
    }

    pub(in super::super) fn is_browsing_results(&self, hwnd: HWND) -> bool {
        self.edit.keyboard_highlight.get() == KeyboardHighlight::Browsing
            || self.is_results_window(hwnd)
    }

    pub(in super::super) fn move_selection(&self, key: VIRTUAL_KEY) -> bool {
        let list = &self.results;
        let items = list.items();
        let Some(last) = items.count().checked_sub(1) else {
            return false;
        };
        let current = items.selected();
        let page = || {
            win32::client_rect(list.hwnd).map_or(1, |r| {
                ((r.bottom - r.top) / list.row_height.get()).max(1) as usize
            })
        };
        let next = match key {
            VK_HOME => 0,
            VK_END => last,
            VK_UP => current.map_or(last, |i| i.saturating_sub(1)),
            VK_DOWN => current.map_or(0, |i| (i + 1).min(last)),
            VK_PRIOR => current.map_or(0, |i| i.saturating_sub(page())),
            VK_NEXT => current.map_or(0, |i| (i + page()).min(last)),
            _ => return false,
        };
        self.edit.set_highlight(KeyboardHighlight::Browsing);
        self.request_open();
        items.select(Some(next));
        true
    }

    pub(in super::super) fn open_or_pending(&self) -> bool {
        let list = &self.results;
        list.open_pending.get() || list.visible()
    }

    pub(in super::super) fn request_open(&self) {
        let list = &self.results;
        if list.items().count() == 0 {
            self.edit.just_focused.set(false);
        } else if !self.open_or_pending() {
            list.open_pending
                .set(win32::post(self.parent, WM_SHOW_PROCESS_RESULTS).is_ok());
        }
    }

    pub(in super::super) fn show_pending(&self) {
        // 열기 메시지가 도착하기 전에 포커스가 바뀌거나 목록이 비었을 수 있음
        let list = &self.results;
        if list.open_pending.take()
            && self.accepts_keyboard_input_from(unsafe { GetFocus() })
            && let Some(layout) = self.popup_layout(list.items().count())
            && list.position(layout, false)
        {
            popup_list::show_search(list.hwnd, || {
                if animation_setting_enabled(SPI_GETCLIENTAREAANIMATION)
                    && animation_setting_enabled(SPI_GETCOMBOBOXANIMATION)
                    && !crate::windows_app::ui::theme::high_contrast_is_enabled_or_unknown()
                {
                    list.reveal.start(list.hwnd, layout);
                }
            });
        }
    }

    pub(in super::super) fn hide_popup(&self, confirmed: Option<usize>) {
        let list = &self.results;
        list.open_pending.set(false);
        let had_highlight = self.edit.set_highlight(KeyboardHighlight::None);
        let visible = list.visible();
        if visible {
            unsafe {
                let _ = ShowWindow(list.hwnd, SW_HIDE);
            }
        }
        // 닫히는 순간 강조 표시가 이전 항목으로 튀지 않도록 목록을 숨긴 뒤 선택을 복원
        if visible || had_highlight {
            list.items().select_if_changed(confirmed);
        }
    }
    pub(super) fn set_results_font(&self, font: HGDIOBJ) {
        let list = &self.results;
        win32::set_font(list.hwnd, font, false);
        let height = popup_list::row_height(list.hwnd, font);
        list.row_height.set(height);
        list.items().set_row_height(height);
        if list.visible() {
            self.refresh_popup(list.items().count());
        }
    }

    fn refresh_popup(&self, count: usize) {
        self.reposition_popup(count);
        popup_list::redraw_list(self.results.hwnd);
    }

    pub(super) fn reposition_visible_popup(&self) -> bool {
        !self.results.visible() || self.reposition_popup(self.results.items().count())
    }

    fn reposition_popup(&self, count: usize) -> bool {
        self.popup_layout(count)
            .is_some_and(|layout| self.results.position(layout, true))
    }

    fn popup_layout(&self, count: usize) -> Option<PopupLayout> {
        if count == 0 {
            return None;
        }
        popup_layout(
            win32::window_rect(self.edit.frame)?,
            super::super::window_position::work_area_rect(self.parent),
            self.results.row_height.get(),
            count.min(MAX_POPUP_ROWS),
        )
    }

    pub(super) fn handle_results(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let list = &self.results;
        let hwnd = list.hwnd;
        let hiding = message == WM_SHOWWINDOW && wparam.0 == 0;
        if hiding
            || (message == WM_WINDOWPOSCHANGED && !list.visible())
            || matches!(
                message,
                LB_RESETCONTENT
                    | LB_ADDSTRING
                    | LB_INSERTSTRING
                    | LB_DELETESTRING
                    | LB_SETITEMDATA
                    | WM_DISPLAYCHANGE
                    | WM_DPICHANGED
                    | WM_SETFONT
                    | WM_FONTCHANGE
                    | WM_SETTINGCHANGE
                    | WM_SYSCOLORCHANGE
                    | WM_THEMECHANGED
            )
        {
            list.images.take();
            if hiding {
                list.reveal.finish(hwnd, false);
            }
            let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
            // 기본 처리 중 WM_DRAWITEM이 들어오면 이전 행이 캐시에 다시 남을 수 있음
            list.images.take();
            return result;
        }
        let clicked = match message {
            WM_TIMER if wparam.0 == Reveal::TIMER => {
                list.reveal.tick(hwnd);
                return LRESULT(0);
            }
            WM_SETCURSOR
                if win32::loword(lparam.0 as u32) as u32 == HTCLIENT
                    && result_index_at_cursor(hwnd).is_some()
                    && win32::set_hand_cursor_if_enabled(hwnd) =>
            {
                return LRESULT(1);
            }
            // 마우스가 목록을 스쳐도 방향키로 고른 항목은 클릭할 때까지 유지
            WM_MOUSEMOVE if !self.edit.has_keyboard_highlight() => {
                list.items()
                    .select_if_changed(win32::list_item_at(hwnd, lparam));
                None
            }
            WM_LBUTTONUP => win32::list_item_at(hwnd, lparam),
            _ => None,
        };
        let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        if let Some(row) = clicked {
            // 다음 목록 갱신에서 같은 행 번호가 다른 PID를 가리키기 전에 확정
            unsafe { win32::send(self.parent, WM_PROCESS_SEARCH_RESULT_CHOSEN, row, 0) };
        }
        result
    }
}

fn result_index_at_cursor(hwnd: HWND) -> Option<usize> {
    let mut point = POINT::default();
    if unsafe { GetCursorPos(&mut point) }.is_err()
        || !unsafe { ScreenToClient(hwnd, &mut point).as_bool() }
    {
        return None;
    }
    win32::list_item_at(hwnd, crate::windows_app::ui::geometry::point_lparam(point))
}

#[cfg(test)]
mod tests;
