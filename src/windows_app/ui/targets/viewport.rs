use super::super::prelude::*;
use super::scrollbar::Scrollbar;
use std::cell::Cell;
// 행과 선택이 바뀌는 중에도 목록 상자가 보낸 메시지에서 접근하는 화면 상태
#[derive(Default)]
pub(in super::super) struct Viewport {
    pub(in super::super) bottom: Cell<Option<usize>>,
    pub(super) mouse_focus: Cell<bool>,
    wheel: Cell<i32>,
    pub(in super::super) scrollbar: Scrollbar,
}

pub(super) fn last_row_fits(list: HWND, last: usize, client: RECT) -> bool {
    win32::list_item_rect(list, last).is_some_and(|r| r.bottom <= client.bottom)
}

fn page_rows(list: HWND, rows: impl Iterator<Item = usize>, mut pixels: i32) -> usize {
    let mut count = 0;
    for row in rows {
        let height = unsafe { win32::send(list, LB_GETITEMHEIGHT, row, 0).0 as i32 };
        if height <= 0 || height > pixels {
            break;
        }
        count += 1;
        pixels -= height;
    }
    count.max(1)
}

pub(super) fn first_for_bottom(list: HWND, end: usize, height: i32) -> usize {
    end + 1 - page_rows(list, (0..=end).rev(), height)
}

pub(super) fn wheel_lines() -> u32 {
    let mut lines = 3u32;
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            Some((&raw mut lines).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
    lines
}

pub(super) fn wheel_steps(remainder: &mut i32, delta: i32) -> i32 {
    if delta != 0 && remainder.signum() != delta.signum() {
        *remainder = 0;
    }
    *remainder += delta;
    let steps = *remainder / WHEEL_DELTA as i32;
    *remainder %= WHEEL_DELTA as i32;
    steps
}

pub(super) fn wheel_top(
    list: HWND,
    top: isize,
    last: usize,
    height: i32,
    steps: i32,
    lines: u32,
) -> usize {
    let top = top.max(0) as usize;
    let mut next = top;
    if lines == u32::MAX {
        for _ in 0..steps.unsigned_abs() {
            if steps > 0 && next > 0 {
                next = first_for_bottom(list, next - 1, height);
            } else if steps < 0 && next < last {
                next += page_rows(list, next..last, height);
            } else {
                break;
            }
        }
    } else {
        next = (top as i64 - i64::from(steps) * i64::from(lines)).clamp(0, last as i64) as usize;
    }
    if next <= top {
        next
    } else {
        next.min(first_for_bottom(list, last, height)).max(top)
    }
}

pub(super) fn update_view(list: HWND, change: impl FnOnce()) {
    // 기본 목록이 이전 화면의 픽셀을 밀어내지 않도록 새 위치가 정해진 뒤 한 번에 다시 그림
    let redraw = unsafe { GetWindowLongPtrW(list, GWL_STYLE) } as u32 & WS_VISIBLE.0 != 0;
    if redraw {
        unsafe { win32::send(list, WM_SETREDRAW, 0, 0) };
    }
    change();
    if redraw {
        unsafe { win32::send(list, WM_SETREDRAW, 1, 0) };
    }
    refresh_frame(list);
}

pub(super) fn refresh_frame(list: HWND) {
    let _ = win32::redraw(list, None, RDW_INVALIDATE | RDW_FRAME | RDW_ERASE);
}

impl Viewport {
    pub(super) fn scroll_wheel(&self, list: HWND, wparam: WPARAM) {
        let delta = i32::from(win32::hiword(wparam.0 as u32) as i16);
        let mut partial = self.wheel.get();
        let steps = wheel_steps(&mut partial, delta);
        self.wheel.set(partial);
        if steps == 0 {
            return;
        }
        let Some(last) = NativeItems::List(list).count().checked_sub(1) else {
            return;
        };
        let Some(client) = win32::client_rect(list) else {
            return;
        };
        let top = super::top_row(list);
        let lines = wheel_lines();
        let next = wheel_top(list, top, last, client.bottom, steps, lines);
        let aligned_above_end = steps < 0
            && self.bottom.get().is_some_and(|i| i < last)
            && !last_row_fits(list, last, client);
        if lines == 0 || (top == next as isize && !aligned_above_end) {
            return;
        }
        self.bottom.set(None);
        update_view(list, || unsafe {
            DefSubclassProc(list, LB_SETTOPINDEX, WPARAM(next), LPARAM(0));
        });
    }

    pub(super) fn after_message(&self, hwnd: HWND, message: u32, wparam: WPARAM) {
        if matches!(
            message,
            WM_VSCROLL
                | WM_KEYDOWN
                | WM_CHAR
                | WM_SIZE
                | LB_SETSEL
                | LB_SETCARETINDEX
                | LB_SETTOPINDEX
        ) && unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32 & WS_VISIBLE.0 != 0
        {
            win32::invalidate_control(hwnd);
        }
        self.scrollbar.after_message(hwnd, message, wparam);
    }

    pub(super) fn focus_row(&self, list: HWND, row: Option<usize>) {
        self.focus(list);
        super::selection::select_only(list, row);
    }

    pub(super) fn focus(&self, list: HWND) {
        if unsafe { IsWindowVisible(list) }.as_bool() {
            // 클릭할 때 WM_SETFOCUS가 이전 행을 다시 선택하지 않도록 함
            let previous = self.mouse_focus.replace(true);
            win32::focus(list);
            self.mouse_focus.set(previous);
        }
    }
}
