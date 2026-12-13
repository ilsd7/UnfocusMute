use super::super::prelude::*;
use super::super::{
    geometry::{move_pixels, place_after},
    win32::{control_rect_in_parent, font_text_height, ime_handles_key, single_line_edit_rect},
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
    let inset = px(7).max(px(1).max(1) + 1);
    let edit_rect = single_line_edit_rect(frame_rect, text_height, (inset, inset), 0, px);
    move_pixels(edit, edit_rect, false) && place_after(frame, edit).is_ok()
}

pub(super) fn install_note_edit_ime_handler(edit: HWND) -> Result<()> {
    unsafe { super::TargetNotePrompt::attach_subclass(edit, 1, 0) }
        .context("install note edit IME handler")
}

impl Subclass for super::TargetNotePrompt {
    unsafe fn handle(
        (hwnd, message, wparam, lparam): ControlMessage,
        id: usize,
        composing: usize,
    ) -> LRESULT {
        if matches!(
            message,
            WM_IME_STARTCOMPOSITION | WM_IME_ENDCOMPOSITION | WM_KILLFOCUS
        ) {
            let active = usize::from(message == WM_IME_STARTCOMPOSITION);
            if active != composing {
                let _ = unsafe { Self::attach_subclass(hwnd, id, active) };
            }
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_edit_keeps_composition_keys_and_restores_dialog_shortcuts() {
        use super::super::super::win32::{send, test_message};
        use super::super::tests::message_only_edit;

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
