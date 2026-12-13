mod process_row;
use super::prelude::*;
pub(super) use process_row::RowImages;
mod rows;
pub(super) use rows::{TEXT_INSET as ROW_TEXT_MARGIN, owner_draw, row_height};

use super::shapes;
use super::theme::{active_palette, high_contrast_is_enabled_or_unknown, panel_brush};
use super::win32::{client_rect, invalidate_control, redraw, set_region, window_rect};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_TRANSITIONS_FORCEDISABLED,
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
        .and_then(|row| win32::list_item_rect(list, row))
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
    unsafe { PopupKind::attach_subclass(list, kind as usize, indicator.0 as usize) }
        .context("install dropdown list painter")?;
    win32::set_ex_style(list, WS_EX_LAYERED, true);
    present(list);
    // 목록을 펼치는 효과가 두 번 보이지 않게 DWM 애니메이션 끄기
    win32::set_dwm_u32(list, DWMWA_TRANSITIONS_FORCEDISABLED, 1);
    theme_frame(list);
    Ok(())
}

fn theme_frame(hwnd: HWND) {
    let border = if high_contrast_is_enabled_or_unknown() {
        DWMWA_COLOR_DEFAULT
    } else {
        active_palette().border.0
    };
    win32::set_dwm_u32(hwnd, DWMWA_BORDER_COLOR, border);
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
        win32::set_ex_style(hwnd, WS_EX_LAYERED, false);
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

impl Subclass for PopupKind {
    unsafe fn handle(
        (hwnd, message, wp, lp): ControlMessage,
        id: usize,
        indicator: usize,
    ) -> LRESULT {
        let default = || unsafe { DefSubclassProc(hwnd, message, wp, lp) };
        match message {
            _ if super::theme::theme_changed(hwnd, message) => {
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
                if let Some(flags) =
                    unsafe { (lp.0 as *const WINDOWPOS).as_ref() }.map(|pos| pos.flags)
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
            _ => {}
        }
        default()
    }
}
