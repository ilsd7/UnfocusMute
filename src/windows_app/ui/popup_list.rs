use super::prelude::*;
mod rows;
pub(super) use rows::{TEXT_INSET as ROW_TEXT_MARGIN, clear_rows, owner_draw, row_height};

use super::shapes::popup;
use super::theme::{active_palette, high_contrast_is_enabled_or_unknown, panel_brush};
use super::win32::{client_rect, invalidate_control, redraw, set_region, window_rect};
use windows::Win32::Graphics::Dwm::{
    DWMWA_BORDER_COLOR, DWMWA_COLOR_DEFAULT, DWMWA_TRANSITIONS_FORCEDISABLED,
};

pub(super) const MAX_POPUP_ROWS: usize = 12;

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

fn bounds(hwnd: HWND) -> Option<RECT> {
    let (width, height) = rect_size(window_rect(hwnd)?);
    (width > 0 && height > 0).then(|| edges(0, 0, width, height))
}

pub(super) fn restore_shape(hwnd: HWND, edge: popup::Edge, redraw: bool) {
    if let Some(rect) = bounds(hwnd) {
        edge.clip(hwnd, rect, redraw);
    }
}

fn set_opacity(hwnd: HWND, alpha: u8) -> bool {
    unsafe { SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA) }.is_ok()
}

fn transparent(hwnd: HWND) -> bool {
    let mut alpha = u8::MAX;
    unsafe { GetLayeredWindowAttributes(hwnd, None, Some(&mut alpha), None) }.is_ok() && alpha == 0
}

fn present(hwnd: HWND) {
    if !set_opacity(hwnd, u8::MAX) {
        win32::set_ex_style(hwnd, WS_EX_LAYERED, false);
    }
}

fn paint_first_frame(hwnd: HWND) {
    let animation_clip = clear_animation_clip(hwnd);
    redraw(hwnd, None, REDRAW_LIST | RDW_UPDATENOW);
    unsafe {
        let _ = GdiFlush();
    }
    if let Some(mut clip) = animation_clip {
        set_region(hwnd, std::mem::take(&mut *clip), false);
    }
}

pub(super) fn show_search(hwnd: HWND, reveal: impl FnOnce()) {
    let buffered = set_opacity(hwnd, 0);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }
    paint_first_frame(hwnd);
    if buffered {
        reveal();
    }
    present(hwnd);
    place_edge(hwnd, popup::Edge::Search);
}

/// 모서리 복원이 먼저 실행되지 않도록 투명한 첫 프레임에는 전체 크기의 사각 영역 사용
fn clear_animation_clip(hwnd: HWND) -> Option<Owned<HRGN>> {
    if !transparent(hwnd) {
        return None;
    }
    let rect = bounds(hwnd)?;
    let clip = win32::window_region(hwnd)?;
    set_region(hwnd, unsafe { CreateRectRgnIndirect(&rect) }, false).then_some(clip)
}

fn place_edge(hwnd: HWND, edge: popup::Edge) {
    if !unsafe { IsWindowVisible(hwnd) }.as_bool() || transparent(hwnd) {
        return;
    }
    if let Some(window) = window_rect(hwnd) {
        let (w, h) = rect_size(window);
        let mut clip = RECT::default();
        // 위로 펼쳐지는 목록도 표시 중인 높이만 따라가도록 세로 범위만 사용
        let bounds = match unsafe { GetWindowRgnBox(hwnd, &mut clip) } {
            NULLREGION => RECT::default(),
            SIMPLEREGION | COMPLEXREGION => edges(0, clip.top.max(0), w, clip.bottom.min(h)),
            _ => edges(0, 0, w, h),
        };
        edge.place(hwnd, bounds, window);
    }
}

impl Subclass for PopupKind {
    unsafe fn handle(
        (hwnd, message, wp, lp): ControlMessage,
        id: usize,
        indicator: usize,
    ) -> LRESULT {
        let native = id == PopupKind::NativeCombo as usize;
        let edge = if native {
            popup::Edge::NativeCombo
        } else {
            popup::Edge::Search
        };
        let paint_border = |dc| {
            if let Some(rect) = bounds(hwnd) {
                edge.paint(dc, rect, &active_palette());
            }
        };
        let default = || unsafe { DefSubclassProc(hwnd, message, wp, lp) };
        match message {
            _ if super::theme::theme_changed(hwnd, message) => {
                theme_frame(hwnd);
                restore_shape(hwnd, edge, false);
                redraw_list(hwnd);
            }
            WM_LBUTTONDOWN if native => {
                // 목록은 대화상자의 자식이 아니므로 키보드로 열고 마우스로 고른 경우도 반영
                win32::update_focus_cues(HWND(indicator as _), UIS_SET);
            }
            WM_SIZE => {
                let result = default();
                restore_shape(hwnd, edge, false);
                return result;
            }
            // 목록 행은 둥근 테두리 안쪽까지 그려지므로 클라이언트를 다시 그린 뒤에도 테두리 복원
            WM_NCPAINT | WM_PAINT if !high_contrast_is_enabled_or_unknown() => {
                if native && unsafe { GetWindowRgnBox(hwnd, &mut RECT::default()) }.0 == 0 {
                    restore_shape(hwnd, edge, false);
                }
                let result = default();
                if let Some(dc) = DeviceContext::window(hwnd) {
                    paint_border(dc.handle());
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
                    paint_border(HDC(wp.0 as _));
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
            WM_DESTROY => edge.close(hwnd),
            WM_WINDOWPOSCHANGING | WM_WINDOWPOSCHANGED => {
                let Some(pos) = (unsafe { (lp.0 as *const WINDOWPOS).as_ref() }) else {
                    return default();
                };
                let flags = pos.flags;
                let opening = native && flags.contains(SWP_SHOWWINDOW);
                if message == WM_WINDOWPOSCHANGING {
                    edge.changing(hwnd, HWND(indicator as _), flags);
                    if opening {
                        set_opacity(hwnd, 0);
                    }
                } else {
                    let result = default();
                    if opening {
                        paint_first_frame(hwnd);
                        present(hwnd);
                    }
                    place_edge(hwnd, edge);
                    if flags.0 & (SWP_SHOWWINDOW.0 | SWP_HIDEWINDOW.0) != 0 {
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

#[cfg(test)]
#[test]
fn first_frame_temporarily_expands_a_rounded_animation_clip() {
    let window = win32::TestWindow::popup([0, 0, 120, 80], None);
    let hwnd = window.controls.hwnd;
    win32::set_ex_style(hwnd, WS_EX_LAYERED, true);
    assert!(set_opacity(hwnd, 0));
    let part = edges(0, 0, 120, 32);
    assert!(popup::Edge::NativeCombo.clip(hwnd, part, false));
    let original = win32::window_region(hwnd).unwrap();
    paint_first_frame(hwnd);
    let saved = clear_animation_clip(hwnd).unwrap();
    assert!(unsafe { EqualRgn(*original, *saved) }.as_bool());
    let mut area = RECT::default();
    assert_eq!(unsafe { GetWindowRgnBox(hwnd, &mut area) }, SIMPLEREGION);
    assert_eq!(area, bounds(hwnd).unwrap());
}
