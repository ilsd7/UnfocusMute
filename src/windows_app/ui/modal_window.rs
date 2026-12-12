use super::constants::{ID_QUIT, WM_TRAY_ICON};
use super::tray::TrayEvent;
use super::win32::{
    dispatch_dialog_message, get_message, post_command, system_command_closes_or_minimizes,
};
use crate::windows_app::error::Result;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, IsWindowEnabled};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOTOWNER, GetAncestor, GetForegroundWindow, IsChild, IsWindow, IsWindowVisible, MSG,
    PostQuitMessage, SW_SHOW, SetForegroundWindow, ShowWindow, WM_CLOSE, WM_COMMAND, WM_SYSCOMMAND,
};

pub(super) struct ModalOwner {
    hwnd: HWND,
    focus: HWND,
    was_enabled: bool,
    deferred_quit: Option<HWND>,
}

impl ModalOwner {
    pub(super) fn capture(hwnd: HWND) -> Self {
        Self {
            hwnd,
            focus: unsafe { GetFocus() },
            was_enabled: false,
            deferred_quit: None,
        }
    }

    fn disable(&mut self) {
        self.was_enabled = unsafe { IsWindowEnabled(self.hwnd).as_bool() };
        if self.was_enabled {
            super::win32::enable_control(self.hwnd, false);
        }
    }

    fn blocks(&mut self, dialog: HWND, msg: &MSG) -> bool {
        let owner = self.hwnd;
        let owner_command = matches!(msg.message, WM_CLOSE | WM_COMMAND | WM_TRAY_ICON)
            || (msg.message == WM_SYSCOMMAND && system_command_closes_or_minimizes(msg.wParam));
        if !owner_command
            || owner.is_invalid()
            || (msg.hwnd != owner && msg.hwnd != unsafe { GetAncestor(owner, GA_ROOTOWNER) })
        {
            return false;
        }
        if msg.message == WM_TRAY_ICON
            && TrayEvent::from_callback(msg.lParam) == Some(TrayEvent::Activate)
        {
            super::single_instance::show_main_window(dialog);
        } else if msg.message == WM_COMMAND && msg.wParam.0 == ID_QUIT as usize && msg.lParam.0 == 0
        {
            self.deferred_quit = Some(msg.hwnd);
        }
        true
    }

    pub(super) fn close_dialog(self, dialog: HWND, destroy: impl FnOnce()) {
        let foreground = self.was_enabled
            && unsafe { IsWindow(Some(dialog)).as_bool() && GetForegroundWindow() == dialog };
        if self.was_enabled {
            super::win32::enable_control(self.hwnd, true);
        }
        // 다른 앱에서 포커스를 뺏지 않도록 대화상자가 전면에 있을 때만 부모 창으로 먼저 복귀
        if foreground && unsafe { IsWindowVisible(self.hwnd).as_bool() } {
            unsafe {
                let _ = SetForegroundWindow(self.hwnd);
            }
        }
        destroy();
        unsafe {
            if foreground
                && GetForegroundWindow() == self.hwnd
                && IsChild(self.hwnd, self.focus).as_bool()
                && IsWindowEnabled(self.focus).as_bool()
                && IsWindowVisible(self.focus).as_bool()
            {
                super::win32::focus(self.focus);
            }
        }
        if let Some(hwnd) = self.deferred_quit {
            let _ = post_command(hwnd, ID_QUIT);
        }
    }
}

pub(super) unsafe fn run_modal_message_loop(
    mut owner: Option<&mut ModalOwner>,
    hwnd: HWND,
    finished: &mut dyn FnMut(HWND) -> bool,
) -> Result<()> {
    if let Some(owner) = owner.as_mut() {
        owner.disable();
    }
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
    let mut msg = MSG::default();
    while !finished(hwnd) && unsafe { IsWindowVisible(hwnd).as_bool() } {
        if !unsafe { get_message(&mut msg)? } {
            unsafe { PostQuitMessage(msg.wParam.0 as i32) };
            break;
        }
        if owner.as_mut().is_some_and(|owner| owner.blocks(hwnd, &msg)) {
            continue;
        }
        dispatch_dialog_message(hwnd, &msg);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::win32::{TestWindow, test_message};
    use super::*;
    use windows::Win32::Foundation::WPARAM;
    use windows::Win32::UI::WindowsAndMessaging::{PM_REMOVE, PeekMessageW, WM_CONTEXTMENU};

    #[test]
    fn closing_a_modal_reposts_one_quit_and_discards_other_owner_commands() {
        let window = TestWindow::popup([0; 4], None);
        let hwnd = window.controls.hwnd;
        let settings = TestWindow::popup([0; 4], Some(hwnd));
        let settings_hwnd = settings.controls.hwnd;
        let dialog = HWND::default();
        let mut owner = ModalOwner {
            hwnd: settings_hwnd,
            focus: HWND::default(),
            was_enabled: false,
            deferred_quit: None,
        };
        let mut msg = test_message(hwnd, WM_COMMAND, 0, 0);
        for target in [hwnd, settings_hwnd] {
            let tray = test_message(target, WM_TRAY_ICON, 0, WM_CONTEXTMENU as isize);
            assert!(owner.blocks(dialog, &tray));
        }
        assert!(owner.blocks(dialog, &msg));
        msg.wParam = WPARAM(ID_QUIT as usize);
        assert!(owner.blocks(dialog, &msg));
        assert!(owner.blocks(dialog, &msg));
        owner.close_dialog(dialog, || {});
        let next = |msg: &mut MSG| unsafe {
            PeekMessageW(msg, Some(hwnd), WM_COMMAND, WM_COMMAND, PM_REMOVE).as_bool()
        };
        assert!(next(&mut msg));
        assert_eq!(msg.wParam.0, ID_QUIT as usize);
        assert!(!next(&mut msg));
    }
}
