use super::{loword, send, window_rect, window_text_len};
use crate::windows_app::ui::choice_combo;
use crate::windows_app::ui::constants::{
    ID_ISSUE_DIALOG_DETAIL, ID_LANGUAGE_PROMPT_COMBO, ID_PROCESS_SOURCE, ID_RUNNING,
    ID_SETTINGS_WINDOW_LANGUAGE, ID_TARGET_NOTE_EDIT, ID_TARGETS,
};
use std::cell::Cell;
use windows::Win32::Foundation::{HWND, LRESULT, RECT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, IsWindowEnabled, VIRTUAL_KEY, VK_DOWN, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE,
    VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DC_HASDEFID, DM_GETDEFID, DM_SETDEFID, GetDlgCtrlID, GetNextDlgTabItem, IsChild, MSG,
    UIS_CLEAR, UIS_SET, UISF_HIDEFOCUS, WM_CHANGEUISTATE, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_RBUTTONDOWN,
};

fn handle(dialog: HWND, msg: &MSG) -> bool {
    let key = VIRTUAL_KEY(msg.wParam.0 as u16);
    let arrow = matches!(key, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT);
    let action = match msg.message {
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => UIS_SET,
        WM_KEYDOWN if arrow || matches!(key, VK_TAB | VK_SPACE | VK_RETURN) => UIS_CLEAR,
        _ => return false,
    };
    let current = msg.hwnd;
    if current != dialog && !unsafe { IsChild(dialog, current).as_bool() } {
        return false;
    }
    unsafe {
        send(
            dialog,
            WM_CHANGEUISTATE,
            (action | (UISF_HIDEFOCUS << 16)) as usize,
            0,
        )
    };
    if action != UIS_CLEAR || !arrow || !plain_key() || unsafe { GetFocus() } != current {
        return false;
    }
    let Some(next) = destination(dialog, msg, key) else {
        return false;
    };
    if next != current {
        super::focus(next);
    }
    true
}

fn destination(dialog: HWND, msg: &MSG, key: VIRTUAL_KEY) -> Option<HWND> {
    let current = msg.hwnd;
    let horizontal = matches!(key, VK_LEFT | VK_RIGHT);
    let id = unsafe { GetDlgCtrlID(current) };
    let uses_arrow = match id {
        ID_ISSUE_DIALOG_DETAIL => true,
        ID_TARGETS => !horizontal,
        ID_RUNNING => horizontal && window_text_len(current) > 0,
        ID_TARGET_NOTE_EDIT => horizontal || control_wants_message(msg),
        ID_PROCESS_SOURCE | ID_LANGUAGE_PROMPT_COMBO | ID_SETTINGS_WINDOW_LANGUAGE => {
            !horizontal || choice_combo::dropped(current)
        }
        _ => false,
    };
    if uses_arrow {
        return None;
    }
    let previous = matches!(key, VK_LEFT | VK_UP);
    let next_stop = |item| unsafe { GetNextDlgTabItem(dialog, item, previous) }.ok();
    let first = next_stop((current != dialog).then_some(current))?;
    if horizontal || current == dialog {
        return Some(first);
    }
    let from = window_rect(current)?;
    let mut best = None;
    let mut candidate = first;
    while candidate != current {
        if let Some(rank) =
            window_rect(candidate).and_then(|r| vertical_distance(from, r, previous))
            && best.is_none_or(|(score, _)| rank < score)
        {
            best = Some((rank, candidate));
        }
        candidate = next_stop(Some(candidate))?;
        if candidate == first {
            break;
        }
    }
    Some(best.map_or(current, |(_, hwnd)| hwnd))
}

fn vertical_distance(from: RECT, to: RECT, up: bool) -> Option<(i32, i32, i32)> {
    let dy = if up {
        from.top - to.bottom
    } else {
        to.top - from.bottom
    };
    let dx = 0.max(from.left - to.right).max(to.left - from.right);
    let centers = (from.left + from.right - to.left - to.right).abs();
    (dy >= 0).then_some((dy + dx, dx, centers))
}

pub(in crate::windows_app::ui) fn plain_key() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        GetKeyState, VK_CONTROL, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    };
    [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
        .into_iter()
        .all(|key| unsafe { GetKeyState(i32::from(key.0)) } >= 0)
}

pub(in crate::windows_app::ui) fn ime_handles_key(
    message: u32,
    key: WPARAM,
    composing: bool,
) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_PROCESSKEY;
    use windows::Win32::UI::WindowsAndMessaging::{WM_KEYDOWN, WM_KEYFIRST, WM_KEYLAST};
    (WM_KEYFIRST..=WM_KEYLAST).contains(&message)
        && (composing || (message == WM_KEYDOWN && key.0 == usize::from(VK_PROCESSKEY.0)))
}

pub(in crate::windows_app::ui) fn dispatch_message(msg: &MSG) {
    use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, TranslateMessage};
    unsafe {
        let _ = TranslateMessage(msg);
        DispatchMessageW(msg);
    }
}

pub(in crate::windows_app::ui) fn dispatch_dialog_message(dialog: HWND, msg: &MSG) {
    use windows::Win32::UI::WindowsAndMessaging::IsDialogMessageW;
    if !handle(dialog, msg)
        && !activate_dialog_control(dialog, msg)
        && !unsafe { IsDialogMessageW(dialog, msg).as_bool() }
    {
        dispatch_message(msg);
    }
}

fn control_wants_message(msg: &MSG) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::DLGC_WANTMESSAGE;
    dialog_code(msg.hwnd, Some(msg)) & DLGC_WANTMESSAGE as isize != 0
}

fn dialog_code(hwnd: HWND, key: Option<&MSG>) -> isize {
    use windows::Win32::UI::WindowsAndMessaging::WM_GETDLGCODE;
    let (wp, lp) = key.map_or((0, 0), |msg| {
        (msg.wParam.0, std::ptr::from_ref(msg) as isize)
    });
    unsafe { send(hwnd, WM_GETDLGCODE, wp, lp) }.0
}

fn activate_dialog_control(dialog: HWND, msg: &MSG) -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
    use windows::Win32::UI::WindowsAndMessaging::{BM_CLICK, DLGC_BUTTON};
    let key = VIRTUAL_KEY(msg.wParam.0 as u16);
    if msg.message != WM_KEYDOWN
        || !matches!(key, VK_RETURN | VK_SPACE | VK_ESCAPE)
        || !unsafe { IsChild(dialog, msg.hwnd).as_bool() }
        || !plain_key()
    {
        return false;
    }
    let repeated = msg.lParam.0 & (1 << 30) != 0;
    if key == VK_RETURN && dialog_code(msg.hwnd, None) & DLGC_BUTTON as isize != 0 {
        if !repeated && unsafe { IsWindowEnabled(msg.hwnd).as_bool() } {
            unsafe { send(msg.hwnd, BM_CLICK, 0, 0) };
        }
        return true;
    }
    if key != VK_ESCAPE && choice_combo::activate_with_key(msg.hwnd, repeated) {
        return true;
    }
    // 조합을 막 끝낸 Enter나 Esc를 누르고 있어도 대화상자가 저장되거나 닫히지 않게 함
    repeated && matches!(key, VK_RETURN | VK_ESCAPE) && !control_wants_message(msg)
}

pub(in crate::windows_app::ui) fn default_button_message_result(
    message: u32,
    wparam: WPARAM,
    default_button_id: &Cell<i32>,
) -> Option<LRESULT> {
    match message {
        DM_GETDEFID => {
            let default_id = u32::from(loword(default_button_id.get() as u32));
            Some(LRESULT(((DC_HASDEFID << 16) | default_id) as isize))
        }
        DM_SETDEFID => {
            default_button_id.set(i32::from(loword(wparam.0 as u32)));
            Some(LRESULT(1))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_app::ui::win32::{ChildClass, TestWindow, set_text, test_message};
    use windows::Win32::UI::Controls::WM_MOUSELEAVE;
    use windows::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        CBS_DROPDOWNLIST, SW_HIDE, ShowWindow, WINDOW_STYLE, WM_QUERYUISTATE, WS_TABSTOP,
    };

    #[test]
    fn default_button_messages_preserve_the_native_command_id() {
        let id = Cell::new(0x12345);
        let send = |message, value| default_button_message_result(message, WPARAM(value), &id);
        let packed = |value| LRESULT(((DC_HASDEFID << 16) | value) as isize);
        assert_eq!(send(DM_GETDEFID, 0), Some(packed(0x2345)));
        assert_eq!(send(DM_SETDEFID, 42), Some(LRESULT(1)));
        assert_eq!(send(WM_MOUSELEAVE, 0), None);
        assert_eq!(id.get(), 42);
        assert_eq!(send(DM_GETDEFID, 0), Some(packed(42)));
    }

    #[test]
    fn keyboard_navigation_respects_control_layout_and_editing() {
        // Windows가 포커스 표시를 자식에게 전파하려면 실제 최상위 창이 필요
        let window = TestWindow::popup([0, 0, 270, 120], None);
        let controls = window.controls;
        let host = controls.hwnd;
        let control = |class, id, bounds, style| {
            controls
                .create(
                    class,
                    "",
                    WS_TABSTOP | WINDOW_STYLE(style as u32),
                    bounds,
                    id,
                )
                .unwrap()
        };
        let button = |id, bounds| control(ChildClass::Button, id, bounds, 0);
        let status = button(1, [0, 0, 60, 20]);
        let settings = button(2, [145, 0, 40, 20]);
        let search = control(ChildClass::Edit, ID_RUNNING, [0, 30, 90, 20], 0);
        let scope = control(
            ChildClass::ComboBox,
            ID_PROCESS_SOURCE,
            [92, 30, 45, 20],
            CBS_DROPDOWNLIST,
        );
        let pid = controls.checkbox(3, "PID", [142, 30, 43, 20]).unwrap();
        let hidden = button(4, [190, 30, 35, 20]);
        let disabled = button(5, [230, 30, 35, 20]);
        unsafe {
            let _ = ShowWindow(hidden, SW_HIDE);
            let _ = EnableWindow(disabled, false);
        }
        let list = control(ChildClass::ListBox, ID_TARGETS, [0, 60, 210, 60], 0);
        let msg = |hwnd, key: VIRTUAL_KEY| test_message(hwnd, WM_KEYDOWN, key.0.into(), 0);
        let arrow = |hwnd, key| destination(host, &msg(hwnd, key), key);
        for (hwnd, key, next) in [
            (host, VK_RIGHT, Some(status)),
            (status, VK_RIGHT, Some(settings)),
            (status, VK_UP, Some(status)),
            (status, VK_DOWN, Some(search)),
            (settings, VK_DOWN, Some(pid)),
            (pid, VK_UP, Some(settings)),
            (search, VK_RIGHT, Some(scope)),
            (scope, VK_RIGHT, Some(pid)),
            (scope, VK_DOWN, None),
            (pid, VK_RIGHT, Some(list)),
            (list, VK_DOWN, None),
            (list, VK_LEFT, Some(pid)),
            (list, VK_RIGHT, Some(status)),
        ] {
            assert_eq!(arrow(hwnd, key), next, "{hwnd:?} {key:?}");
        }
        set_text(search, "blender");
        assert_eq!(arrow(search, VK_RIGHT), None);
        assert_eq!(arrow(search, VK_UP), Some(status));
        unsafe {
            let _ = EnableWindow(list, false);
        }
        assert_eq!(arrow(pid, VK_DOWN), Some(pid));
        assert_eq!(arrow(pid, VK_RIGHT), Some(status));

        let hidden_focus =
            || unsafe { send(pid, WM_QUERYUISTATE, 0, 0).0 & UISF_HIDEFOCUS as isize != 0 };
        handle(host, &msg(pid, VK_TAB));
        assert!(!hidden_focus());
        handle(host, &test_message(pid, WM_LBUTTONDOWN, 0, 0));
        assert!(hidden_focus());
        handle(host, &msg(pid, VK_TAB));
        assert!(!hidden_focus());
    }
}
