use crate::windows_app::{
    error::{AppError, Result, last_error},
    ui::geometry::place_after,
};
use std::ffi::c_void;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{HGDIOBJ, RDW_INVALIDATE, RedrawWindow};
use windows::Win32::UI::Controls::{BST_CHECKED, BST_UNCHECKED};
use windows::Win32::UI::Input::KeyboardAndMouse::{EnableWindow, SetFocus};
use windows::Win32::UI::Shell::{SUBCLASSPROC, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    BM_GETCHECK, BM_SETCHECK, CREATESTRUCTW, GWLP_USERDATA, GetClientRect, GetMessageW,
    GetWindowLongPtrW, GetWindowRect, HWND_TOP, MSG, PostMessageW, SC_CLOSE, SC_MINIMIZE, SW_HIDE,
    SW_SHOW, SendMessageW, SetWindowLongPtrW, ShowWindow, WM_COMMAND, WM_KILLFOCUS, WM_SETFOCUS,
    WM_SETFONT,
};

const SYSTEM_COMMAND_MASK: usize = 0xfff0;

/// WM_NCCREATE의 lParam은 메시지 처리 중 유효한 CREATESTRUCTW 주소
pub(in crate::windows_app::ui) unsafe fn bind_window_data(hwnd: HWND, creation: LPARAM) {
    if let Some(create) = unsafe { (creation.0 as *const CREATESTRUCTW).as_ref() } {
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
}

pub(in crate::windows_app::ui) fn window_data(hwnd: HWND) -> *const c_void {
    unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const c_void }
}

pub(in crate::windows_app::ui) fn clear_window_data(hwnd: HWND) {
    unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0) };
}

#[cfg(test)]
pub(in crate::windows_app::ui) fn reset_test_keyboard() {
    use windows::Win32::UI::Input::KeyboardAndMouse::SetKeyboardState;

    // 키 메시지를 직접 보내면 테스트 스레드의 보조키 상태는 그대로 남음
    unsafe { SetKeyboardState(&[0; 256]) }.expect("reset test thread keyboard state");
}

#[cfg(test)]
pub(crate) fn test_message(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> MSG {
    MSG {
        hwnd,
        message,
        wParam: WPARAM(wparam),
        lParam: LPARAM(lparam),
        ..Default::default()
    }
}

pub(in crate::windows_app::ui) unsafe fn get_message(msg: &mut MSG) -> Result<bool> {
    let result = unsafe { GetMessageW(msg, None, 0, 0).0 };
    match result {
        -1 => Err(last_error("GetMessageW")),
        0 => Ok(false),
        _ => Ok(true),
    }
}

/// 콜백과 콜백 데이터는 서브클래스가 제거될 때까지 유효해야 함
pub(in crate::windows_app::ui) unsafe fn attach_subclass(
    hwnd: HWND,
    proc: SUBCLASSPROC,
    id: usize,
    data: usize,
    error: &'static str,
) -> Result<()> {
    if unsafe { SetWindowSubclass(hwnd, proc, id, data) }.as_bool() {
        Ok(())
    } else {
        Err(AppError::from(error))
    }
}

pub(in crate::windows_app::ui) fn system_command_closes_or_minimizes(wparam: WPARAM) -> bool {
    [SC_CLOSE, SC_MINIMIZE].contains(&((wparam.0 & SYSTEM_COMMAND_MASK) as u32))
}

pub(in crate::windows_app::ui) fn redraw_frame_on_focus_change(frame: HWND, message: u32) {
    if matches!(message, WM_SETFOCUS | WM_KILLFOCUS) {
        invalidate_control(frame);
    }
}

pub(in crate::windows_app::ui) fn invalidate_control(hwnd: HWND) -> bool {
    redraw(hwnd, None, RDW_INVALIDATE)
}

pub(in crate::windows_app::ui) fn place_control_on_top(hwnd: HWND) -> bool {
    place_after(hwnd, HWND_TOP).is_ok()
}

pub(in crate::windows_app::ui) fn set_checkbox(hwnd: HWND, checked: bool) {
    let value = if checked { BST_CHECKED } else { BST_UNCHECKED };
    unsafe { send(hwnd, BM_SETCHECK, value.0 as usize, 0) };
}

pub(in crate::windows_app::ui) fn is_checked(hwnd: HWND) -> bool {
    unsafe { send(hwnd, BM_GETCHECK, 0, 0).0 as u32 == BST_CHECKED.0 }
}

pub(in crate::windows_app::ui) fn loword(value: u32) -> u16 {
    (value & 0xffff) as u16
}

pub(in crate::windows_app::ui) fn hiword(value: u32) -> u16 {
    ((value >> 16) & 0xffff) as u16
}

pub(in crate::windows_app::ui) struct Command {
    pub(in crate::windows_app::ui) id: i32,
    pub(in crate::windows_app::ui) notification: u16,
    pub(in crate::windows_app::ui) source: HWND,
}

impl Command {
    pub(in crate::windows_app::ui) fn from_message(wp: WPARAM, lp: LPARAM) -> Self {
        let word = wp.0 as u32;
        Self {
            id: i32::from(loword(word)),
            notification: hiword(word),
            source: HWND(lp.0 as _),
        }
    }
}

/// 포인터로 넘긴 데이터는 SendMessageW가 돌아올 때까지 유효해야 함
pub(in crate::windows_app::ui) unsafe fn send(
    hwnd: HWND,
    message: u32,
    wparam: usize,
    lparam: isize,
) -> LRESULT {
    unsafe { SendMessageW(hwnd, message, Some(WPARAM(wparam)), Some(LPARAM(lparam))) }
}

pub(in crate::windows_app::ui) fn set_font(control: HWND, font: HGDIOBJ, redraw: bool) {
    unsafe {
        send(control, WM_SETFONT, font.0 as usize, redraw as isize);
    }
}

pub(in crate::windows_app::ui) fn redraw(
    hwnd: HWND,
    area: Option<&RECT>,
    flags: windows::Win32::Graphics::Gdi::REDRAW_WINDOW_FLAGS,
) -> bool {
    unsafe { RedrawWindow(Some(hwnd), area.map(std::ptr::from_ref), None, flags).as_bool() }
}

pub(in crate::windows_app::ui) fn show_control(hwnd: HWND, visible: bool) {
    unsafe {
        let _ = ShowWindow(hwnd, if visible { SW_SHOW } else { SW_HIDE });
    }
}

pub(in crate::windows_app::ui) fn enable_control(hwnd: HWND, enabled: bool) {
    let _ = unsafe { EnableWindow(hwnd, enabled) };
}

pub(in crate::windows_app::ui) fn focus(hwnd: HWND) {
    let _ = unsafe { SetFocus(Some(hwnd)) };
}

pub(in crate::windows_app::ui) fn client_rect(hwnd: HWND) -> Option<RECT> {
    let mut bounds = RECT::default();
    unsafe { GetClientRect(hwnd, &mut bounds) }.ok()?;
    Some(bounds)
}

pub(in crate::windows_app::ui) fn window_rect(hwnd: HWND) -> Option<RECT> {
    let mut bounds = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut bounds) }.ok()?;
    Some(bounds)
}

pub(in crate::windows_app::ui) fn redraw_children(hwnd: HWND, area: Option<&RECT>) {
    use windows::Win32::Graphics::Gdi::{RDW_ALLCHILDREN, RDW_ERASE};
    redraw(hwnd, area, RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN);
}

pub(in crate::windows_app::ui) fn post(hwnd: HWND, message: u32) -> windows::core::Result<()> {
    unsafe { PostMessageW(Some(hwnd), message, WPARAM(0), LPARAM(0)) }
}

pub(in crate::windows_app::ui) fn post_command(hwnd: HWND, id: i32) -> windows::core::Result<()> {
    unsafe { PostMessageW(Some(hwnd), WM_COMMAND, WPARAM(id as usize), LPARAM(0)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_command_detection_recognizes_only_close_and_minimize() {
        for command in [SC_CLOSE, SC_CLOSE | 0x0002, SC_MINIMIZE] {
            assert!(system_command_closes_or_minimizes(WPARAM(command as usize)));
        }
        assert!(!system_command_closes_or_minimizes(WPARAM(0xf120)));
        assert!(!system_command_closes_or_minimizes(WPARAM(0)));
    }
}
