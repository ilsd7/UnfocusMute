use super::super::prelude::*;
use super::super::search_picker::PickerSuggestion;
use super::AppWindow;
use win32::plain_key;

impl AppWindow {
    pub(in super::super) fn handle_pretranslated_message(&mut self, msg: &MSG) -> bool {
        if self.handle_target_drag_wheel(msg) || self.handle_target_reorder_key(msg) {
            return true;
        }
        let picker = self.search.picker.as_deref();
        if msg.message == WM_LBUTTONDOWN && picker.is_some_and(|p| msg.hwnd == p.edit()) {
            self.open_process_results();
            return false;
        }
        if !matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
            return false;
        }
        let key = VIRTUAL_KEY(msg.wParam.0 as u16);
        if msg.wParam.0 == VK_ESCAPE.0 as usize && self.target_list.drag.is_some() {
            self.target_list.cancel_drag();
            return true;
        }
        let Some(picker) = picker.filter(|p| p.accepts_keyboard_input_from(msg.hwnd)) else {
            return false;
        };

        let confirmed = self.search.request.row();
        if msg.message == WM_SYSKEYDOWN {
            if msg.lParam.0 & (1 << 29) == 0 || !matches!(key, VK_UP | VK_DOWN) {
                return false;
            }
            if key == VK_UP {
                picker.dismiss_to_edit(confirmed);
            } else if !picker.open_or_pending() {
                self.open_process_results();
            }
            return true;
        }

        let repeated = msg.lParam.0 & (1 << 30) != 0;
        match key {
            _ if picker.handles_row_key(key, msg.hwnd) && plain_key() => {
                self.prepare_running_process_picker();
                return self
                    .search
                    .picker
                    .as_ref()
                    .is_some_and(|p| p.move_selection(key));
            }
            VK_F4 if plain_key() => {
                if !repeated {
                    self.toggle_process_results();
                }
            }
            VK_ESCAPE if picker.can_dismiss() => picker.dismiss_to_edit(confirmed),
            VK_LEFT | VK_RIGHT
                if plain_key()
                    && picker.edit() == msg.hwnd
                    && win32::window_text_len(msg.hwnd) == 0 =>
            {
                picker.hide_popup(confirmed);
                return false;
            }
            VK_SPACE if plain_key() => {
                let empty = self.search.input_text().is_empty();
                let browse = picker.accepts_open_key(msg.hwnd, empty && confirmed.is_none());
                if browse && !picker.open_or_pending() {
                    if !repeated {
                        self.open_process_results();
                    }
                } else if picker.is_browsing_results(msg.hwnd) {
                    if !repeated && let Some(row) = picker.selected_result_index() {
                        self.search.choose_result(row);
                    }
                } else {
                    return (browse && empty)
                        || (repeated && (browse || !self.search.request.is_typed()));
                }
            }
            VK_RETURN | VK_TAB => {
                let accept = key == VK_RETURN || plain_key();
                // 제안을 확정한 키를 길게 눌러도 등록이나 포커스 이동까지 이어지지 않게 함
                if accept && repeated {
                    return true;
                }
                let suggestion = if accept {
                    picker.suggestion(msg.hwnd)
                } else {
                    None
                };
                match suggestion {
                    Some(PickerSuggestion::Row(index)) => self.search.choose_result(index),
                    Some(PickerSuggestion::Inline) => {
                        picker.insert_completion();
                        picker.hide_popup(confirmed);
                        self.search_running_processes(false);
                    }
                    None if key == VK_TAB => {
                        picker.hide_popup(confirmed);
                        return false;
                    }
                    None if self.search.can_register() => self.add_process_picker_target(),
                    None => self.open_process_results(),
                }
            }
            _ => return false,
        }
        true
    }
}
