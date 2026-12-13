use super::super::prelude::*;
use super::{invalidate_control, loword, send};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;

const REDRAW_ONLY: u32 = 0;

pub(in super::super) fn track_mouse_leave(hwnd: HWND, flags: TRACKMOUSEEVENT_FLAGS) -> bool {
    let mut tracking = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: flags,
        hwndTrack: hwnd,
        dwHoverTime: 0,
    };
    unsafe { TrackMouseEvent(&mut tracking) }.is_ok()
}

pub(in super::super) struct Hover<const NOTIFY_MESSAGE: u32>;

impl<const NOTIFY_MESSAGE: u32> Subclass for Hover<NOTIFY_MESSAGE> {
    unsafe fn handle(
        (hwnd, message, wparam, lparam): ControlMessage,
        id: usize,
        hovered: usize,
    ) -> LRESULT {
        let display = HWND(id as _);
        let notify = NOTIFY_MESSAGE != REDRAW_ONLY;
        match message {
            WM_ERASEBKGND if notify || display == hwnd => return LRESULT(1),
            WM_SETCURSOR
                if (notify || u32::from(loword(lparam.0 as u32)) == HTCLIENT)
                    && set_hand_cursor_if_enabled(hwnd) =>
            {
                return LRESULT(1);
            }
            WM_MOUSEMOVE if notify || hovered == 0 => {
                let tracking = track_mouse_leave(hwnd, TME_LEAVE);
                if notify {
                    // 비활성화나 언어 변경으로 숨은 툴팁은 같은 위치에서 마우스가 움직여도 다시 표시
                    unsafe { send(display, NOTIFY_MESSAGE, 1, 0) };
                } else if tracking {
                    set_hover_feedback(hwnd, display, true);
                    invalidate_control(display);
                }
            }
            WM_MOUSELEAVE | WM_NCDESTROY => {
                if notify {
                    unsafe { send(display, NOTIFY_MESSAGE, 0, 0) };
                } else if message == WM_MOUSELEAVE {
                    set_hover_feedback(hwnd, display, false);
                    invalidate_control(display);
                }
            }
            _ => {}
        }
        unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
    }
}

// 마우스 입력을 받는 창과 다시 그릴 창이 다를 수 있어 그릴 창의 핸들을 서브클래스 ID로 사용
pub(in super::super) fn set_hover_feedback(hwnd: HWND, display: HWND, hovered: bool) {
    let _ = unsafe {
        Hover::<REDRAW_ONLY>::attach_subclass(hwnd, display.0 as usize, usize::from(hovered))
    };
}

pub(in super::super) fn control_is_hovered(hwnd: HWND, display: HWND) -> bool {
    Hover::<REDRAW_ONLY>::subclass_data(hwnd, display.0 as usize) == Some(1)
}

pub(in super::super) fn set_hand_cursor_if_enabled(hwnd: HWND) -> bool {
    if hwnd.0.is_null() || unsafe { !IsWindowEnabled(hwnd).as_bool() } {
        return false;
    }

    let Ok(cursor) = (unsafe { LoadCursorW(None, IDC_HAND) }) else {
        return false;
    };
    unsafe {
        let _ = SetCursor(Some(cursor));
    }
    true
}

#[cfg(test)]
#[test]
fn mouse_leave_clears_only_the_hovered_control() {
    let window = win32::TestWindow::hidden([0; 4]);
    let button = window.controls.button(1, "", [0; 4]).unwrap();
    let frame = window.child(win32::LABEL, WINDOW_STYLE(0), [0; 4]);
    let combo = window.child(win32::COMBO, WINDOW_STYLE(0), [0; 4]);
    set_hover_feedback(button, button, true);
    set_hover_feedback(combo, frame, true);
    assert!(control_is_hovered(combo, frame));
    assert!(!control_is_hovered(combo, combo));
    unsafe { send(combo, WM_MOUSELEAVE, 0, 0) };
    assert!(!control_is_hovered(combo, frame));
    assert!(control_is_hovered(button, button));
    unsafe { send(button, WM_MOUSELEAVE, 0, 0) };
    assert!(!control_is_hovered(button, button));
}
