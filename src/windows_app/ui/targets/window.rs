use super::super::{
    geometry::{lparam_point, point_is_in_rect, point_lparam},
    prelude::*,
    win32::list_item_rect,
    window_proc::WindowState,
};
use super::{
    MK_CONTROL, MK_SHIFT, selection, set_top_row, target_list_row_at_client_point, top_row,
    viewport,
};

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
    let view = &state.target_view;
    let borrow_app = || state.app.try_borrow_mut().ok();
    let mut point = lparam_point(lparam);
    let hit = target_list_row_at_client_point(hwnd, point);
    if message == WM_RBUTTONDOWN {
        if let Some(mut app) = borrow_app() {
            app.target_list.cancel_drag();
        }
        if let Some((row, _)) = hit {
            view.focus(hwnd);
            if !selection::selected(hwnd, row) {
                selection::select_only(hwnd, Some(row));
            }
        }
        return None;
    }
    let Some((row, _)) = hit else {
        if !borrow_app().is_some_and(|app| app.search.dismiss_results()) {
            view.focus_row(hwnd, None);
        }
        return None;
    };
    let ctrl = wparam.0 & MK_CONTROL != 0;
    let shift = wparam.0 & MK_SHIFT != 0;
    if ctrl || shift {
        view.focus(hwnd);
        let top = top_row(hwnd);
        let bottom = view.bottom.get();
        viewport::update_view(hwnd, || {
            if shift {
                selection::extend_to(hwnd, row, ctrl);
            } else {
                selection::mark(hwnd, row, !selection::selected(hwnd, row));
                selection::move_caret(hwnd, row);
            }
            if top != top_row(hwnd) {
                set_top_row(hwnd, top as usize);
            }
            view.bottom.set(bottom);
        });
        return None;
    }
    if message == WM_LBUTTONDOWN
        && borrow_app().is_some_and(|mut app| app.begin_target_drag(hwnd, row, point))
    {
        return None;
    }
    // 기본 목록은 행 단위로 스크롤하므로 하단에 맞춰 그린 행을 클릭하면 원래 좌표로 변환
    if bottom_gap(hwnd, top_row(hwnd), view.bottom.get()) > 0 {
        view.focus_row(hwnd, Some(row));
        if let Some(rect) = displayed_row_rect(hwnd, row, 0) {
            point.y = (rect.top + rect.bottom) / 2;
            lparam = point_lparam(point);
        }
    }
    Some(lparam)
}

impl Subclass for super::TargetList {
    unsafe fn handle(
        (hwnd, message, wparam, mut lparam): ControlMessage,
        _: usize,
        ref_data: usize,
    ) -> LRESULT {
        let Some(state) = (unsafe { (ref_data as *const WindowState).as_ref() }) else {
            return unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        };

        let view = &state.target_view;
        let gap = |top| bottom_gap(hwnd, top, view.bottom.get());
        if matches!(
            message,
            WM_MOUSEMOVE
                | WM_MOUSEWHEEL
                | WM_LBUTTONUP
                | WM_CAPTURECHANGED
                | WM_CANCELMODE
                | WM_KILLFOCUS
                | WM_TIMER
        ) && state
            .app
            .try_borrow_mut()
            .is_ok_and(|mut app| app.handle_target_drag(hwnd, message, wparam, lparam))
        {
            return LRESULT(0);
        }
        match message {
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if wparam.0 == HTVSCROLL as usize => {
                // 기본 처리기가 손잡이 드래그를 마칠 때까지 자체 메시지 루프를 실행함
                view.scrollbar.press(true);
                let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
                view.scrollbar.press(false);
                return result;
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN => {
                let Some(native) = target_click(state, hwnd, message, wparam, lparam) else {
                    return LRESULT(0);
                };
                lparam = native;
            }
            WM_MOUSEWHEEL => {
                view.scroll_wheel(hwnd, wparam);
                return LRESULT(0);
            }
            WM_KEYDOWN | WM_CHAR => selection::prepare_navigation(hwnd, message, wparam),
            LB_SETCARETINDEX
                if wparam.0 != usize::MAX
                    && let Some(rect) = list_item_rect(hwnd, wparam.0)
                    && let Some(client) = win32::client_rect(hwnd) =>
            {
                if rect.top < 0 {
                    view.bottom.set(None);
                } else if rect.bottom > client.bottom {
                    view.bottom.set(Some(wparam.0));
                }
            }
            WM_SIZE | LB_RESETCONTENT | LB_SETITEMHEIGHT => {
                view.bottom.set(None);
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
                    return unsafe { DefSubclassProc(hwnd, message, wparam, point_lparam(point)) };
                }
            }
            WM_PAINT | WM_PRINTCLIENT if let Ok(app) = state.app.try_borrow() => {
                let top = top_row(hwnd);
                let gap = gap(top);
                let paint = |dc| app.paint_target_list(dc, top.max(0) as usize, gap);
                if message == WM_PAINT {
                    win32::with_paint(hwnd, paint);
                    view.after_message(hwnd, message, wparam);
                } else {
                    paint(HDC(wparam.0 as _));
                }
                return LRESULT(0);
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_REFRESH_TARGET_SCROLL => {
                viewport::refresh_frame(hwnd);
                return LRESULT(0);
            }
            WM_NCDESTROY => {
                win32::clear_accessible_text(hwnd);
                view.after_message(hwnd, message, wparam);
                unsafe {
                    return DefSubclassProc(hwnd, message, wparam, lparam);
                }
            }
            _ => {}
        }

        let scroll = match message {
            WM_KEYDOWN | WM_CHAR | WM_VSCROLL | LB_SETTOPINDEX => view.bottom.get(),
            _ => None,
        }
        .map(|end| (end, top_row(hwnd), selection::caret(hwnd)));
        let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        if let Some((end, before, caret)) = scroll
            && (before != top_row(hwnd)
                || selection::caret(hwnd).is_some_and(|i| Some(i) != caret && i > end))
        {
            view.bottom.set(None);
        }
        if message == WM_SETFOCUS && !view.mouse_focus.get() && selection::count(hwnd) == 0 {
            selection::select_only(hwnd, selection::caret(hwnd));
        } else if message == WM_KILLFOCUS
            && let Ok(parent) = unsafe { GetParent(hwnd) }
            && unsafe { IsChild(parent, HWND(wparam.0 as _)).as_bool() }
        {
            selection::select_only(hwnd, None);
        }
        view.after_message(hwnd, message, wparam);
        result
    }
}
