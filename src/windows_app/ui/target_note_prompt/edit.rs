use super::super::{
    geometry::{move_pixels, place_after},
    theme::px,
    win32::{
        attach_subclass, centered_single_line_edit_rect, control_rect_in_parent, font_text_height,
        ime_handles_key,
    },
};
use crate::windows_app::error::Result;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::HGDIOBJ;
use windows::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    DLGC_WANTMESSAGE, MSG, WM_GETDLGCODE, WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION,
    WM_KILLFOCUS, WM_NCDESTROY,
};

pub(super) fn center_single_line_edit_in_frame(
    parent: HWND,
    frame: HWND,
    edit: HWND,
    font: HGDIOBJ,
) -> bool {
    let Some(frame_rect) = control_rect_in_parent(parent, frame) else {
        return false;
    };
    let frame_height = frame_rect.bottom.saturating_sub(frame_rect.top).max(1);
    let text_height =
        (font_text_height(edit, font)).unwrap_or_else(|| frame_height.saturating_sub(px(2)).max(1));
    let border_inset = px(1).max(1);
    let horizontal_inset = px(7).max(border_inset + 1);
    let edit_rect = centered_single_line_edit_rect(
        frame_rect,
        text_height,
        horizontal_inset,
        horizontal_inset,
        border_inset,
        px(2),
        0,
    );
    move_pixels(edit, edit_rect, false) && place_after(frame, edit).is_ok()
}

pub(super) fn install_note_edit_ime_handler(edit: HWND) -> Result<()> {
    unsafe {
        attach_subclass(
            edit,
            Some(note_edit_proc),
            1,
            0,
            "install note edit IME handler",
        )
    }
}

unsafe extern "system" fn note_edit_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    id: usize,
    composing: usize,
) -> LRESULT {
    match message {
        WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION | WM_KILLFOCUS => {
            let active = usize::from(message == WM_IME_STARTCOMPOSITION);
            if active != composing {
                unsafe {
                    let _ = SetWindowSubclass(hwnd, Some(note_edit_proc), id, active);
                }
            }
        }
        WM_NCDESTROY => unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(note_edit_proc), id);
        },
        _ => {}
    }
    let native = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    if message == WM_GETDLGCODE
        && let Some(msg) = unsafe { (lparam.0 as *const MSG).as_ref() }
        && ime_handles_key(msg.message, msg.wParam, composing != 0)
    {
        LRESULT(native.0 | DLGC_WANTMESSAGE as isize)
    } else {
        native
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_edit_keeps_composition_keys_and_restores_dialog_shortcuts() {
        use super::super::super::win32::{send, test_message};
        use super::super::tests::message_only_edit;
        use windows::Win32::UI::Input::KeyboardAndMouse::{
            VIRTUAL_KEY, VK_ESCAPE, VK_RETURN, VK_TAB,
        };
        use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;

        unsafe extern "system" fn isolate_ime(
            hwnd: HWND,
            message: u32,
            wp: WPARAM,
            lp: LPARAM,
            _id: usize,
            _data: usize,
        ) -> LRESULT {
            if matches!(
                message,
                WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION | WM_KILLFOCUS
            ) {
                LRESULT(0)
            } else {
                unsafe { DefSubclassProc(hwnd, message, wp, lp) }
            }
        }

        let (_window, edit) = message_only_edit("");
        let query = |key: VIRTUAL_KEY| {
            let msg = test_message(edit, WM_KEYDOWN, key.0.into(), 0);
            unsafe { send(edit, WM_GETDLGCODE, msg.wParam.0, (&raw const msg) as isize).0 }
        };
        let keys = [VK_RETURN, VK_ESCAPE, VK_TAB];
        let native = keys.map(query);
        assert!(
            native
                .iter()
                .all(|code| code & DLGC_WANTMESSAGE as isize == 0)
        );
        unsafe { assert!(SetWindowSubclass(edit, Some(isolate_ime), 2, 0).as_bool()) };
        install_note_edit_ime_handler(edit).unwrap();
        for end in [WM_IME_ENDCOMPOSITION, WM_KILLFOCUS] {
            unsafe { send(edit, WM_IME_STARTCOMPOSITION, 0, 0) };
            assert_eq!(
                keys.map(query),
                native.map(|code| code | DLGC_WANTMESSAGE as isize)
            );
            unsafe { send(edit, end, 0, 0) };
            assert_eq!(keys.map(query), native);
        }
        let _ = unsafe { RemoveWindowSubclass(edit, Some(isolate_ime), 2) };
    }
}
