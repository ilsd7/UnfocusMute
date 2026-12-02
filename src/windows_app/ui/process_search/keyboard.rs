use super::super::search_picker::PickerSuggestion;
use super::{AppWindow, win32};
use win32::plain_key;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_DOWN, VK_ESCAPE, VK_F4, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{MSG, WM_KEYDOWN, WM_LBUTTONDOWN, WM_SYSKEYDOWN};

impl AppWindow {
    pub(in crate::windows_app::ui) fn handle_pretranslated_message(&mut self, msg: &MSG) -> bool {
        if self.handle_target_drag_wheel(msg) || self.handle_target_reorder_key(msg) {
            return true;
        }
        let picker = self.search.picker.as_ref();
        if msg.message == WM_LBUTTONDOWN && picker.is_some_and(|picker| msg.hwnd == picker.edit()) {
            self.open_process_results();
            return false;
        }
        if !matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
            return false;
        }
        if msg.wParam.0 == VK_ESCAPE.0 as usize && self.target_drag.is_some() {
            self.cancel_target_drag();
            return true;
        }

        let Some(process_picker) = picker else {
            return false;
        };
        if !process_picker.accepts_keyboard_input_from(msg.hwnd) {
            return false;
        }

        let key = VIRTUAL_KEY(msg.wParam.0 as u16);
        let repeated = msg.lParam.0 & (1 << 30) != 0;
        let confirmed = self.search.request.row();
        if msg.message == WM_SYSKEYDOWN {
            if msg.lParam.0 & (1 << 29) == 0 || !matches!(key, VK_UP | VK_DOWN) {
                return false;
            }
            if key == VK_UP {
                process_picker.dismiss_to_edit(confirmed);
            } else if !process_picker.open_or_pending() {
                self.open_process_results();
            }
            return true;
        }
        if process_picker.handles_row_key(key, msg.hwnd) && plain_key() {
            self.prepare_running_process_picker();
            return self
                .search
                .picker
                .as_ref()
                .is_some_and(|picker| picker.move_selection(key));
        }
        match key {
            VK_F4 if plain_key() => {
                if !repeated {
                    self.toggle_process_results();
                }
                true
            }
            VK_ESCAPE if process_picker.can_dismiss() => {
                process_picker.dismiss_to_edit(confirmed);
                true
            }
            VK_LEFT | VK_RIGHT
                if plain_key()
                    && process_picker.edit() == msg.hwnd
                    && win32::window_text_len(msg.hwnd) == 0 =>
            {
                process_picker.hide_popup(confirmed);
                false
            }
            VK_SPACE if plain_key() => {
                let empty = self.search.input_text().is_empty();
                let browse =
                    process_picker.accepts_open_key(msg.hwnd, empty && confirmed.is_none());
                if browse && !process_picker.open_or_pending() {
                    if !repeated {
                        self.open_process_results();
                    }
                    true
                } else if process_picker.is_browsing_results(msg.hwnd) {
                    if !repeated && let Some(row) = process_picker.selected_result_index() {
                        self.commit_process_result(row);
                    }
                    true
                } else {
                    (browse && empty) || (repeated && (browse || !self.search.request.is_typed()))
                }
            }
            VK_RETURN | VK_TAB => {
                let suggestion = if key == VK_TAB && !plain_key() {
                    None
                } else {
                    // 제안을 확정한 키를 길게 눌러도 등록이나 포커스 이동까지 이어지지 않게 함
                    if repeated {
                        return true;
                    }
                    process_picker.suggestion(msg.hwnd)
                };
                match suggestion {
                    Some(PickerSuggestion::Row(index)) => self.commit_process_result(index),
                    Some(PickerSuggestion::Inline) => {
                        process_picker.insert_completion();
                        process_picker.hide_popup(confirmed);
                        self.search_running_processes(false);
                    }
                    None if key == VK_TAB => {
                        process_picker.hide_popup(confirmed);
                        return false;
                    }
                    None if self.can_register_input() => self.add_process_picker_target(),
                    None => self.open_process_results(),
                }
                true
            }
            _ => false,
        }
    }
}
