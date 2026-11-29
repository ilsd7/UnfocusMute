use super::{DONE, HANDLED};
use crate::windows_app::ui::constants::{ID_TARGETS, WM_REFRESH_TARGET_SCROLL};
use crate::windows_app::ui::{checkbox, main_paint, popup_menu, win32};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::UI::WindowsAndMessaging::*;

pub(super) unsafe fn handle_window_surface(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    match message {
        WM_QUERYENDSESSION => return Some(HANDLED),
        WM_ENDSESSION if wparam.0 == 0 => return Some(DONE),
        _ => {}
    }
    if let Some(result) = unsafe {
        win32::control_paint_message(
            hwnd,
            message,
            wparam,
            lparam,
            Some(checkbox::HostSurface::Page),
        )
    } {
        return Some(result);
    }
    match message {
        WM_INITMENUPOPUP => popup_menu::init_popup(hwnd, HMENU(wparam.0 as _)),
        WM_SHOWWINDOW if wparam.0 != 0 => {
            // 창이 뜬 뒤에야 스크롤바 위치가 정해질 수 있어 다음 메시지에서 다시 그림
            if let Ok(list) = unsafe { GetDlgItem(Some(hwnd), ID_TARGETS) } {
                let _ = win32::post(list, WM_REFRESH_TARGET_SCROLL);
            }
        }
        WM_DRAWITEM => return unsafe { main_paint::draw_without_app(lparam) },
        WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {
            return unsafe { main_paint::control_color_without_app(message, wparam, lparam) };
        }
        WM_ERASEBKGND => return Some(HANDLED),
        WM_PAINT => {
            win32::with_paint(hwnd, |dc| main_paint::paint_surface(hwnd, dc));
            return Some(DONE);
        }
        WM_PRINTCLIENT if wparam.0 != 0 => {
            main_paint::paint_surface(hwnd, HDC(wparam.0 as _));
            return Some(DONE);
        }
        _ => {}
    }
    None
}
