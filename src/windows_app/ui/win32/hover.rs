use super::{invalidate_control, loword, send};
use std::ffi::c_void;
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    IsWindowEnabled, TME_LEAVE, TRACKMOUSEEVENT, TRACKMOUSEEVENT_FLAGS, TrackMouseEvent,
};
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetPropW, HTCLIENT, IDC_HAND, LoadCursorW, RemovePropW, SetCursor, SetPropW, WM_ERASEBKGND,
    WM_MOUSEMOVE, WM_NCDESTROY, WM_SETCURSOR,
};
use windows::core::{PCWSTR, w};

const HOVER_SUBCLASS_ID: usize = 42;
const REDRAW_ONLY: u32 = 0;
const HOVERED_PROPERTY: PCWSTR = w!("ControlHovered");
pub(super) const FULL_HEIGHT_BUTTON_PROPERTY: PCWSTR = w!("UnfocusMute.FullHeightButton");

fn marker_handle() -> HANDLE {
    HANDLE(std::ptr::dangling_mut::<c_void>())
}

pub(in crate::windows_app::ui) fn set_flat_button_full_height(hwnd: HWND) -> bool {
    unsafe { SetPropW(hwnd, FULL_HEIGHT_BUTTON_PROPERTY, Some(marker_handle())).is_ok() }
}

pub(in crate::windows_app::ui) fn track_mouse_leave(
    hwnd: HWND,
    flags: TRACKMOUSEEVENT_FLAGS,
) -> bool {
    let mut tracking = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: flags,
        hwndTrack: hwnd,
        dwHoverTime: 0,
    };
    unsafe { TrackMouseEvent(&mut tracking) }.is_ok()
}

pub(in crate::windows_app::ui) unsafe extern "system" fn hover_feedback_proc<
    const NOTIFY_MESSAGE: u32,
>(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    subclass_id: usize,
    recipient: usize,
) -> LRESULT {
    let recipient = HWND(recipient as _);
    let notifies_owner = NOTIFY_MESSAGE != REDRAW_ONLY;
    match message {
        WM_ERASEBKGND if notifies_owner || recipient == hwnd => return LRESULT(1),
        WM_SETCURSOR
            if (notifies_owner || loword(lparam.0 as u32) as u32 == HTCLIENT)
                && set_hand_cursor_if_enabled(hwnd) =>
        {
            return LRESULT(1);
        }
        WM_MOUSEMOVE if notifies_owner || !control_is_hovered(hwnd) => unsafe {
            let tracking = track_mouse_leave(hwnd, TME_LEAVE);
            if notifies_owner {
                // 비활성화나 언어 변경으로 숨은 툴팁은 같은 위치에서 마우스가 움직여도 다시 표시
                send(recipient, NOTIFY_MESSAGE, 1, 0);
            } else if tracking {
                let _ = SetPropW(hwnd, HOVERED_PROPERTY, Some(marker_handle()));
                invalidate_control(recipient);
            }
        },
        WM_MOUSELEAVE | WM_NCDESTROY => unsafe {
            if notifies_owner {
                send(recipient, NOTIFY_MESSAGE, 0, 0);
            } else {
                let _ = RemovePropW(hwnd, HOVERED_PROPERTY);
                if message == WM_MOUSELEAVE {
                    invalidate_control(recipient);
                } else {
                    let _ = RemovePropW(hwnd, FULL_HEIGHT_BUTTON_PROPERTY);
                }
            }
            if message == WM_NCDESTROY {
                let _ = RemoveWindowSubclass(
                    hwnd,
                    Some(hover_feedback_proc::<NOTIFY_MESSAGE>),
                    subclass_id,
                );
            }
        },
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, message, wparam, lparam) }
}

pub(in crate::windows_app::ui) unsafe fn install_hover_feedback(hwnd: HWND, display: HWND) {
    unsafe {
        let _ = SetWindowSubclass(
            hwnd,
            Some(hover_feedback_proc::<REDRAW_ONLY>),
            HOVER_SUBCLASS_ID,
            display.0 as usize,
        );
    }
}

pub(in crate::windows_app::ui) fn control_is_hovered(hwnd: HWND) -> bool {
    unsafe { !GetPropW(hwnd, HOVERED_PROPERTY).0.is_null() }
}

pub(in crate::windows_app::ui) fn set_hand_cursor_if_enabled(hwnd: HWND) -> bool {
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
