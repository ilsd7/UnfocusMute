use super::theme::{active_palette, high_contrast_is_enabled_or_unknown, px};
use super::{geometry::edges, shapes, win32};
use std::cell::Cell;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT};
use windows::Win32::UI::Shell::DefSubclassProc;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetPropW, GetScrollBarInfo, GetWindowLongPtrW, HTVSCROLL, LB_GETITEMHEIGHT,
    LB_SETCARETINDEX, LB_SETSEL, LB_SETTOPINDEX, OBJID_VSCROLL, RemovePropW, SCROLLBARINFO,
    SPI_GETWHEELSCROLLLINES, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetPropW, SystemParametersInfoW,
    WHEEL_DELTA, WM_CHAR, WM_KEYDOWN, WM_NCDESTROY, WM_NCLBUTTONUP, WM_NCMOUSELEAVE,
    WM_NCMOUSEMOVE, WM_NCPAINT, WM_PAINT, WM_SETREDRAW, WM_SIZE, WM_VSCROLL, WS_VISIBLE,
};
use windows::core::w;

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

pub(super) fn scroll_wheel(
    list: HWND,
    wparam: WPARAM,
    remainder: &Cell<i32>,
    bottom: &Cell<Option<usize>>,
) {
    let delta = i32::from(win32::hiword(wparam.0 as u32) as i16);
    let mut partial = remainder.get();
    let steps = wheel_steps(&mut partial, delta);
    remainder.set(partial);
    if steps == 0 {
        return;
    }
    let Some(last) = win32::NativeItems::List(list).count().checked_sub(1) else {
        return;
    };
    let Some(client) = win32::client_rect(list) else {
        return;
    };
    let top = super::targets::top_row(list);
    let lines = wheel_lines();
    let next = wheel_top(list, top, last, client.bottom, steps, lines);
    let aligned_above_end =
        steps < 0 && bottom.get().is_some_and(|i| i < last) && !last_row_fits(list, last, client);
    if lines == 0 || (top == next as isize && !aligned_above_end) {
        return;
    }
    bottom.set(None);
    update_view(list, || unsafe {
        DefSubclassProc(list, LB_SETTOPINDEX, WPARAM(next), LPARAM(0));
    });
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

pub(super) fn after_message(hwnd: HWND, message: u32, wparam: WPARAM) {
    let hover = w!("UnfocusMute.ScrollbarHovered");
    unsafe {
        match message {
            WM_NCMOUSEMOVE if wparam.0 == HTVSCROLL as usize => {
                if GetPropW(hwnd, hover).0.is_null()
                    && win32::track_mouse_leave(hwnd, TME_NONCLIENT | TME_LEAVE)
                    && SetPropW(hwnd, hover, Some(HANDLE(std::ptr::dangling_mut()))).is_ok()
                {
                    win32::send(hwnd, WM_NCPAINT, 1, 0);
                }
                return;
            }
            WM_NCMOUSELEAVE | WM_NCDESTROY => {
                let _ = RemovePropW(hwnd, hover);
                if message == WM_NCDESTROY {
                    return;
                }
            }
            WM_VSCROLL | WM_KEYDOWN | WM_CHAR | WM_SIZE | LB_SETSEL | LB_SETCARETINDEX
            | LB_SETTOPINDEX => {
                if GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_VISIBLE.0 != 0 {
                    win32::invalidate_control(hwnd);
                }
                return;
            }
            WM_NCPAINT | WM_PAINT | WM_NCLBUTTONUP => {}
            _ => return,
        }
        if GetPropW(hwnd, hover).0.is_null() {
            paint_resting_bar(hwnd);
        }
    }
}

pub(super) fn refresh_frame(list: HWND) {
    use windows::Win32::Graphics::Gdi::{RDW_ERASE, RDW_FRAME, RDW_INVALIDATE};
    let _ = win32::redraw(list, None, RDW_INVALIDATE | RDW_FRAME | RDW_ERASE);
}

fn resting_geometry(hwnd: HWND) -> Option<(RECT, i32, i32)> {
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_STYLE, GetScrollInfo, GetWindowLongPtrW, SB_VERT, SCROLLINFO, SIF_PAGE, SIF_POS,
        SIF_RANGE, WS_VSCROLL,
    };
    unsafe {
        if GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_VSCROLL.0 == 0 {
            return None;
        }
        let window = win32::window_rect(hwnd)?;
        let client = win32::client_rect(hwnd)?;
        let track = edges(client.right, 0, window.right - window.left, client.bottom);
        let width = track.right - track.left;
        if width <= 0 || track.bottom <= 0 {
            return None;
        }
        let mut info = SCROLLBARINFO {
            cbSize: size_of::<SCROLLBARINFO>() as u32,
            ..Default::default()
        };
        if GetScrollBarInfo(hwnd, OBJID_VSCROLL, &mut info).is_ok()
            && info.xyThumbBottom > info.xyThumbTop
            && info.xyThumbTop >= 0
            && info.xyThumbBottom <= track.bottom
        {
            return Some((track, info.xyThumbTop, info.xyThumbBottom));
        }
        // 처음 그릴 때는 스크롤 범위만 있고 손잡이 위치는 아직 없을 수 있음
        let mut scroll = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
            ..Default::default()
        };
        GetScrollInfo(hwnd, SB_VERT, &mut scroll).ok()?;
        let range = i64::from(scroll.nMax) - i64::from(scroll.nMin) + 1;
        let page = i64::from(scroll.nPage).max(1);
        let usable = i64::from(track.bottom - 2 * width);
        if range <= page || usable <= 0 {
            return None;
        }
        let thumb = (usable * page / range).clamp(i64::from(px(8)).min(usable), usable);
        let position = (i64::from(scroll.nPos) - i64::from(scroll.nMin)).clamp(0, range - page);
        let start = width + (position * (usable - thumb) / (range - page)) as i32;
        Some((track, start, start + thumb as i32))
    }
}

fn paint_resting_bar(hwnd: HWND) {
    if let Some((track, thumb_top, thumb_bottom)) = resting_geometry(hwnd)
        && !high_contrast_is_enabled_or_unknown()
        && let Some(dc) = win32::DeviceContext::window(hwnd)
    {
        let palette = active_palette();
        shapes::fill(dc.handle(), &track, palette.panel);
        let width = px(4).max(2).min(track.right - track.left);
        let left = (track.left + track.right - width) / 2;
        let thumb = edges(left, thumb_top, left + width + 1, thumb_bottom + 1);
        shapes::fill_rounded(dc.handle(), thumb, width, palette.inline_completion);
    }
}
