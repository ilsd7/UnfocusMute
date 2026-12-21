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
        let feedback = |hot: bool| {
            if notify {
                unsafe { send(display, NOTIFY_MESSAGE, usize::from(hot), 0) };
            } else {
                set_hover_feedback(hwnd, display, hot);
                invalidate_control(display);
                if display != hwnd {
                    invalidate_control(hwnd);
                }
            }
        };
        match message {
            WM_ERASEBKGND => return LRESULT(1),
            WM_SETCURSOR
                if (notify || u32::from(loword(lparam.0 as u32)) == HTCLIENT)
                    && set_hand_cursor_if_enabled(hwnd) =>
            {
                return LRESULT(1);
            }
            WM_MOUSEMOVE if notify || hovered == 0 => {
                // 비활성화나 언어 변경으로 숨은 툴팁은 같은 위치에서도 다시 표시
                if track_mouse_leave(hwnd, TME_LEAVE) || notify {
                    feedback(true);
                }
            }
            WM_MOUSELEAVE => feedback(false),
            WM_NCDESTROY if notify => feedback(false),
            _ => {}
        }
        unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
    }
}

// 입력을 받는 컨트롤과 함께 갱신할 프레임의 핸들을 서브클래스 ID로 사용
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
