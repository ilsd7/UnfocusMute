use super::constants::{ID_HIDE, ID_PAUSE, ID_QUIT, ID_SHOW, TRAY_ID, WM_TRAY_ICON};
use super::popup_menu::MenuItem;
use super::state::{StatusIssue, StatusSnapshot};
use super::status_text::pause_action;
use super::win32::{copy_wide_fixed, loword};
use super::{AppWindow, popup_menu, win32};
use crate::i18n::APP_TITLE;
use std::mem::size_of;
use windows::Win32::Foundation::{HWND, LPARAM, POINT};
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETFOCUS,
    NIM_SETVERSION, NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, NOTIFYICONIDENTIFIER,
    Shell_NotifyIconGetRect, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, IsWindowVisible, SW_SHOWNOACTIVATE, SetForegroundWindow,
    ShowWindow, WM_CONTEXTMENU, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
};

// Windows SDK의 NIN_KEYSELECT 정의는 NIN_SELECT | NINF_KEY
const NIN_KEYSELECT: u32 = NIN_SELECT | 1;

#[derive(Debug, Eq, PartialEq)]
pub(super) enum TrayEvent {
    Activate,
    Menu,
}

impl TrayEvent {
    pub(super) fn from_callback(callback: LPARAM) -> Option<Self> {
        let event = callback.0 as u32;
        // 클릭은 버전 4에서 NIN_SELECT로 처리. 버튼을 뗀 메시지는 lParam에 아이콘 ID가 없는 구형 콜백에서만 사용
        match u32::from(loword(event)) {
            NIN_SELECT | NIN_KEYSELECT => Some(Self::Activate),
            WM_LBUTTONUP if event == WM_LBUTTONUP => Some(Self::Activate),
            WM_CONTEXTMENU => Some(Self::Menu),
            WM_RBUTTONUP if event == WM_RBUTTONUP => Some(Self::Menu),
            _ => None,
        }
    }
}

fn tray_identity(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        ..Default::default()
    }
}

fn return_tray_focus(hwnd: HWND) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_SETFOCUS, &tray_identity(hwnd));
    }
}

fn tray_menu_position(hwnd: HWND) -> Option<(POINT, bool)> {
    let icon = NOTIFYICONIDENTIFIER {
        cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
        hWnd: hwnd,
        uID: TRAY_ID,
        ..Default::default()
    };
    let mut cursor = POINT::default();
    let cursor = unsafe { GetCursorPos(&mut cursor) }.ok().map(|()| cursor);
    let Ok(rect) = (unsafe { Shell_NotifyIconGetRect(&icon) }) else {
        return cursor.map(|point| (point, false));
    };
    if let Some(point) = cursor.filter(|p| super::geometry::point_is_in_rect(*p, rect)) {
        return Some((point, false));
    }
    Some((
        POINT {
            x: rect.left + (rect.right - rect.left) / 2,
            y: rect.bottom,
        },
        true,
    ))
}

pub(super) struct TrayMenuRequest {
    parent: HWND,
    items: [MenuItem<'static>; 6],
}

impl TrayMenuRequest {
    pub(super) fn show(self) -> Option<i32> {
        let (point, select_first) = tray_menu_position(self.parent)?;
        unsafe {
            let _ = SetForegroundWindow(self.parent);
        }
        let selected = popup_menu::show(self.parent, point, select_first, &self.items);
        // WM_NULL을 한 번 보내야 다음 우클릭에서도 트레이 메뉴가 제대로 열림
        let _ = win32::post(self.parent, WM_NULL);
        if selected.is_none() && unsafe { GetForegroundWindow() == self.parent } {
            return_tray_focus(self.parent);
        }
        selected
    }
}

impl AppWindow {
    pub(super) fn prepare_hide_to_tray(&mut self) -> bool {
        if !self.tray_added {
            self.publish_tray_tip(self.status_snapshot());
        }
        if self.tray_added {
            self.save_window_placement();
        }
        self.tray_added
    }

    pub(super) fn remove_tray_icon(&mut self) {
        if self.tray_added {
            let data = self.tray_data(APP_TITLE);
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            }
            self.tray_added = false;
        }
    }

    pub(super) fn publish_tray_tip(&mut self, snapshot: StatusSnapshot) {
        snapshot.write_tray_tip(self.strings, &mut self.tray_tip_text_buffer);
        let mut data = self.tray_data(&self.tray_tip_text_buffer);
        let updating = self.tray_added;
        if !updating || !unsafe { Shell_NotifyIconW(NIM_MODIFY, &data).as_bool() } {
            self.tray_added = false;
            if unsafe { Shell_NotifyIconW(NIM_ADD, &data).as_bool() } {
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                unsafe {
                    let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
                }
                self.tray_added = true;
            }
        }
        let detail = (!self.tray_added).then_some(if updating {
            "Shell_NotifyIconW returned FALSE for NIM_MODIFY and NIM_ADD"
        } else {
            "Shell_NotifyIconW(NIM_ADD) returned FALSE"
        });
        self.report_issue(StatusIssue::TrayIconUnavailable, detail);
        if updating {
            self.show_if_tray_missing();
        }
    }

    pub(super) fn restore_tray_icon(&mut self) {
        if !self.runtime.active() {
            return;
        }
        self.publish_tray_tip(self.status_snapshot());
        self.show_if_tray_missing();
    }

    fn show_if_tray_missing(&self) {
        if !self.tray_added
            && !self.runtime.live.ending()
            && !unsafe { IsWindowVisible(self.hwnd).as_bool() }
        {
            unsafe {
                let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
            }
        }
    }

    fn tray_data(&self, tip: &str) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_TRAY_ICON,
            hIcon: self.resources.small_icon,
            ..tray_identity(self.hwnd)
        };
        copy_wide_fixed(tip, &mut data.szTip);
        data
    }

    pub(super) fn prepare_tray_menu(&self) -> TrayMenuRequest {
        use MenuItem::{Command, Separator, Status};

        let strings = self.strings;
        let snapshot = self.status_snapshot();
        let visibility = if unsafe { IsWindowVisible(self.hwnd).as_bool() } {
            Command(ID_HIDE, strings.hide())
        } else {
            Command(ID_SHOW, strings.show())
        };
        TrayMenuRequest {
            parent: self.hwnd,
            items: [
                Status(snapshot.tray_title(strings)),
                Separator,
                visibility,
                Command(ID_PAUSE, pause_action(strings, snapshot.paused)),
                Separator,
                Command(ID_QUIT, strings.quit()),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_opens_once_for_mouse_or_keyboard_activation() {
        use TrayEvent::{Activate, Menu};
        let v4 = |event| LPARAM(((TRAY_ID << 16) | event) as isize);
        for (callback, expected) in [
            (v4(NIN_SELECT), Some(Activate)),
            (v4(NIN_KEYSELECT), Some(Activate)),
            (LPARAM(WM_LBUTTONUP as isize), Some(Activate)),
            (v4(WM_LBUTTONUP), None),
            (v4(WM_RBUTTONUP), None),
            (v4(WM_CONTEXTMENU), Some(Menu)),
            (LPARAM(WM_RBUTTONUP as isize), Some(Menu)),
        ] {
            assert_eq!(TrayEvent::from_callback(callback), expected);
        }
    }
}
