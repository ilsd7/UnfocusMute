mod process_row;
pub(super) use process_row::RowImages;
mod rows;
pub(super) use rows::{TEXT_INSET as ROW_TEXT_MARGIN, owner_draw, row_height};

use super::theme::{active_palette, high_contrast_is_enabled_or_unknown, panel_brush};
use super::win32::{
    DeviceContext, attach_subclass, client_rect, invalidate_control, redraw, set_region,
    window_rect,
};
use super::{geometry::edges, shapes};
use crate::windows_app::error::Result;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, DeleteObject, FillRect, GdiFlush, GetWindowRgn, HDC, RDW_ERASE, RDW_FRAME,
    RDW_INVALIDATE, RDW_UPDATENOW, REDRAW_WINDOW_FLAGS, SetBkColor, SetTextColor, SetWindowRgn,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DefWindowProcW, GWL_EXSTYLE, GetLayeredWindowAttributes, GetWindowLongPtrW, IsWindowVisible,
    LWA_ALPHA, PRF_CHECKVISIBLE, PRF_NONCLIENT, SW_SHOWNOACTIVATE, SWP_HIDEWINDOW, SWP_SHOWWINDOW,
    SetLayeredWindowAttributes, SetWindowLongPtrW, ShowWindow, WINDOWPOS, WM_ERASEBKGND,
    WM_NCDESTROY, WM_NCPAINT, WM_PRINT, WM_PRINTCLIENT, WM_SETTINGCHANGE, WM_SYSCOLORCHANGE,
    WM_THEMECHANGED, WM_WINDOWPOSCHANGED, WM_WINDOWPOSCHANGING, WS_EX_LAYERED,
};

#[derive(Clone, Copy)]
pub(super) enum PopupKind {
    NativeCombo = 1,
    SearchResults,
}

pub(super) fn control_color(wp: WPARAM) -> LRESULT {
    let dc = HDC(wp.0 as _);
    let palette = active_palette();
    unsafe {
        SetTextColor(dc, palette.text);
        SetBkColor(dc, palette.panel);
    }
    LRESULT(panel_brush().0 as isize)
}

pub(super) fn erase_list_background(list: HWND, dc: HDC) -> bool {
    let Some(mut blank) = client_rect(list) else {
        return false;
    };
    // 각 행은 배경까지 직접 그리므로 마지막 행 아래의 빈 곳만 지움
    let items = super::win32::NativeItems::List(list);
    if let Some(last) = items
        .count()
        .checked_sub(1)
        .and_then(|row| super::win32::list_item_rect(list, row))
    {
        blank.top = blank.top.max(last.bottom);
    }
    if blank.top < blank.bottom {
        unsafe { FillRect(dc, &blank, panel_brush()) };
    }
    true
}

const REDRAW_LIST: REDRAW_WINDOW_FLAGS =
    REDRAW_WINDOW_FLAGS(RDW_INVALIDATE.0 | RDW_ERASE.0 | RDW_FRAME.0);

pub(super) fn redraw_list(hwnd: HWND) {
    redraw(hwnd, None, REDRAW_LIST);
}

pub(super) fn install(list: HWND, indicator: HWND, kind: PopupKind) -> Result<()> {
    unsafe {
        attach_subclass(
            list,
            Some(list_proc),
            kind as usize,
            indicator.0 as usize,
            "install dropdown list painter",
        )?;
        let style = GetWindowLongPtrW(list, GWL_EXSTYLE);
        SetWindowLongPtrW(list, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as isize);
        present(list);
        // 목록을 펼치는 효과가 두 번 보이지 않게 DWM 애니메이션 끄기
        let disable = 1i32;
        let _ = DwmSetWindowAttribute(
            list,
            DWMWA_TRANSITIONS_FORCEDISABLED,
            (&raw const disable).cast(),
            size_of::<i32>() as u32,
        );
    }
    theme_frame(list);
    Ok(())
}

fn theme_frame(hwnd: HWND) {
    let border = if high_contrast_is_enabled_or_unknown() {
        DWMWA_COLOR_DEFAULT
    } else {
        active_palette().border.0
    };
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            (&raw const border).cast(),
            size_of::<u32>() as u32,
        );
    }
}

fn paint_frame(hwnd: HWND, dc: HDC) {
    if let Some(r) = window_rect(hwnd) {
        shapes::frame(
            dc,
            &edges(0, 0, r.right - r.left, r.bottom - r.top),
            active_palette().border,
        );
    }
}

fn set_opacity(hwnd: HWND, alpha: u8) -> bool {
    unsafe { SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA) }.is_ok()
}

fn present(hwnd: HWND) {
    if !set_opacity(hwnd, u8::MAX) {
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if style & WS_EX_LAYERED.0 as isize != 0 {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !(WS_EX_LAYERED.0 as isize));
            }
        }
    }
}

fn present_first_frame(hwnd: HWND, before_present: Option<impl FnOnce()>) {
    redraw(hwnd, None, REDRAW_LIST | RDW_UPDATENOW);
    unsafe {
        let _ = GdiFlush();
    }
    if let Some(before_present) = before_present {
        before_present();
    }
    present(hwnd);
}

pub(super) fn show_search(hwnd: HWND, reveal: impl FnOnce()) {
    let buffered = set_opacity(hwnd, 0);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    present_first_frame(hwnd, buffered.then_some(reveal));
}

/// 기본 콤보는 펼쳐질 때 첫 화면이 잘릴 수 있어 투명한 상태로 첫 프레임을 그리는 동안만 영역 제한을 해제
fn clear_animation_clip(hwnd: HWND) -> Option<impl FnOnce()> {
    let mut alpha = u8::MAX;
    unsafe {
        if GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), None).is_err() || alpha != 0 {
            return None;
        }
        let clip = CreateRectRgn(0, 0, 0, 0);
        if clip.0.is_null() {
            return None;
        }
        if GetWindowRgn(hwnd, clip).0 != 0 && SetWindowRgn(hwnd, None, false) != 0 {
            return Some(move || {
                set_region(hwnd, clip, false);
            });
        }
        let _ = DeleteObject(clip.into());
        None
    }
}

unsafe extern "system" fn list_proc(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    indicator: usize,
) -> LRESULT {
    let default = || unsafe { DefSubclassProc(hwnd, message, wp, lp) };
    match message {
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_THEMECHANGED => {
            super::theme::refresh_high_contrast();
            theme_frame(hwnd);
            redraw_list(hwnd);
        }
        WM_NCPAINT if !high_contrast_is_enabled_or_unknown() => {
            let result = default();
            if let Some(dc) = DeviceContext::window(hwnd) {
                paint_frame(hwnd, dc.handle());
            }
            return result;
        }
        WM_PRINT => unsafe {
            let result = DefWindowProcW(hwnd, message, wp, lp);
            let flags = lp.0 as i32;
            if !high_contrast_is_enabled_or_unknown()
                && wp.0 != 0
                && flags & PRF_NONCLIENT != 0
                && (flags & PRF_CHECKVISIBLE == 0 || IsWindowVisible(hwnd).as_bool())
            {
                paint_frame(hwnd, HDC(wp.0 as _));
            }
            return result;
        },
        WM_ERASEBKGND if wp.0 != 0 && erase_list_background(hwnd, HDC(wp.0 as _)) => {
            return LRESULT(1);
        }
        WM_PRINTCLIENT if wp.0 != 0 => {
            if let Some(rect) = client_rect(hwnd) {
                unsafe { FillRect(HDC(wp.0 as _), &rect, panel_brush()) };
            }
        }
        WM_WINDOWPOSCHANGING | WM_WINDOWPOSCHANGED => {
            if let Some(flags) = unsafe { (lp.0 as *const WINDOWPOS).as_ref() }.map(|pos| pos.flags)
                && flags.0 & (SWP_SHOWWINDOW.0 | SWP_HIDEWINDOW.0) != 0
            {
                let opening_combo =
                    id == PopupKind::NativeCombo as usize && flags.contains(SWP_SHOWWINDOW);
                let changing = message == WM_WINDOWPOSCHANGING;
                if changing && opening_combo {
                    set_opacity(hwnd, 0);
                }
                let result = default();
                if !changing {
                    if opening_combo {
                        present_first_frame(hwnd, clear_animation_clip(hwnd));
                    }
                    invalidate_control(HWND(indicator as _));
                }
                return result;
            }
        }
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(list_proc), id);
        },
        _ => {}
    }
    default()
}
