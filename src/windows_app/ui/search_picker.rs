mod cue_fade;
mod edit;
mod field;
mod results;
mod reveal;
mod subclass;
use super::constants::SS_OWNERDRAW_STYLE;
use super::process_choice::ProcessRows;
use super::theme::{Fonts, apply_native_control_theme, px};
use super::win32;
use crate::windows_app::error::Result;
use edit::{KeyboardHighlight, SearchEdit};
use field::ARROW_SLOT_WIDTH;
pub(super) use field::SearchFieldPart;
use results::ResultsList;
use std::rc::Rc;
use subclass::SearchWindows;
pub(super) use subclass::row_images;
use win32::{ChildClass, ControlParent, ime_handles_key};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::HGDIOBJ;
use windows::Win32::UI::Controls::{EM_REPLACESEL, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::WindowsAndMessaging::{
    BS_OWNERDRAW, ES_AUTOHSCROLL, IsWindowVisible, MSG, SYSTEM_PARAMETERS_INFO_ACTION,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW, WINDOW_STYLE, WS_TABSTOP,
};
use windows::core::BOOL;

pub(super) const SEARCH_PICKER_HEIGHT: i32 = 32;

pub(super) const MAX_POPUP_ROWS: usize = 12;

fn animation_setting_enabled(action: SYSTEM_PARAMETERS_INFO_ACTION) -> bool {
    let mut enabled = BOOL(0);
    unsafe {
        SystemParametersInfoW(
            action,
            0,
            Some((&raw mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && enabled.as_bool()
    }
}

/// 검색 결과가 메인 창 아래까지 펼쳐지도록 포커스를 받지 않는 별도 팝업 사용
pub(super) struct SearchPicker {
    windows: Rc<SearchWindows>,
    text_height: i32,
}

impl SearchPicker {
    pub(super) unsafe fn create(
        controls: ControlParent,
        fonts: &Fonts,
        bounds: [i32; 4],
    ) -> Result<Self> {
        let parent = controls.hwnd;
        let [x, y, _, height] = bounds;
        let font = fonts.body.handle();
        let frame = controls.create(
            ChildClass::Label,
            "",
            SS_OWNERDRAW_STYLE,
            bounds,
            super::constants::ID_PROCESS_SEARCH_FRAME,
        )?;
        let edit = controls.create(
            ChildClass::Edit,
            "",
            WS_TABSTOP
                | windows::Win32::UI::WindowsAndMessaging::WS_GROUP
                | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            bounds,
            super::constants::ID_RUNNING,
        )?;
        let toggle = unsafe {
            let hwnd = controls.create(
                ChildClass::Button,
                "",
                WINDOW_STYLE(BS_OWNERDRAW as u32),
                [x, y, ARROW_SLOT_WIDTH, height],
                super::constants::ID_PROCESS_SEARCH_TOGGLE,
            )?;
            win32::install_hover_feedback(hwnd, hwnd);
            hwnd
        };
        let mut picker = Self::from_controls(SearchWindows {
            parent,
            edit: SearchEdit::new(edit, frame),
            toggle,
            results: ResultsList::create(controls, toggle)?,
        })?;
        apply_native_control_theme(edit);
        apply_native_control_theme(picker.windows.results.hwnd);
        picker.set_fonts(font, fonts.list.handle(), true);
        picker.layout(bounds);
        Ok(picker)
    }

    fn from_controls(windows: SearchWindows) -> Result<Self> {
        Ok(Self {
            windows: windows.attach()?,
            text_height: 14,
        })
    }

    pub(super) fn edit(&self) -> HWND {
        self.windows.edit.hwnd
    }

    pub(super) fn click_edit_padding(&self) {
        self.focus_edit();
        self.windows.edit.edit_at_caret();
    }

    pub(super) fn apply_native_theme(&self) {
        apply_native_control_theme(self.windows.edit.hwnd);
        apply_native_control_theme(self.windows.results.hwnd);
        super::popup_list::redraw_list(self.windows.results.hwnd);
    }

    pub(super) fn is_results_window(&self, hwnd: HWND) -> bool {
        !hwnd.0.is_null() && self.windows.results.hwnd == hwnd
    }

    pub(super) fn accepts_keyboard_input_from(&self, hwnd: HWND) -> bool {
        hwnd == self.windows.edit.hwnd || hwnd == self.windows.results.hwnd
    }

    pub(super) fn should_dispatch_to_ime(&self, msg: &MSG) -> bool {
        msg.hwnd == self.edit()
            && ime_handles_key(msg.message, msg.wParam, self.windows.edit.composing.get())
    }

    pub(super) fn suggestion(&self, hwnd: HWND) -> Option<PickerSuggestion> {
        if self.windows.edit.has_keyboard_highlight() {
            return self.selected_result_index().map(PickerSuggestion::Row);
        }
        (hwnd == self.edit() && self.windows.edit.suggestion_rect().is_some())
            .then_some(PickerSuggestion::Inline)
    }

    pub(super) fn set_fonts(&mut self, body_font: HGDIOBJ, list_font: HGDIOBJ, redraw: bool) {
        for hwnd in [self.edit(), self.windows.toggle] {
            win32::set_font(hwnd, body_font, redraw);
        }
        self.text_height = win32::font_text_height(self.edit(), body_font)
            .unwrap_or_else(|| px(14))
            .max(1);
        self.windows.set_results_font(list_font);
    }

    pub(super) fn set_placeholder(&self, cue: &'static str, focused: Option<&'static str>) {
        let edit = &self.windows.edit;
        let previous = edit.placeholder.replace((cue, focused));
        if previous == (cue, focused) {
            return;
        }
        if previous.0 != cue {
            win32::set_accessible_name(edit.hwnd, cue);
        }
        if previous.1 != focused {
            win32::AccessibleText::DESCRIPTION.update_control(edit.hwnd, focused);
        }
        win32::invalidate_control(edit.hwnd);
    }

    pub(super) fn localize_results(&self, strings: &crate::i18n::Strings) {
        win32::set_text(self.windows.toggle, strings.toggle_search_results());
        win32::set_accessible_name(self.windows.results.hwnd, strings.search_results());
    }

    pub(super) fn show_matches(
        &mut self,
        text: &str,
        allow_completion: bool,
        rows: &ProcessRows,
        rows_changed: bool,
        previous: Option<&ProcessRows>,
        sync_edit: bool,
    ) {
        let old_selection = self.selected_result_index();
        let selected = old_selection.and_then(|i| rows.visible_index(previous?.at(i)?));
        if selected.is_none() {
            self.windows.edit.set_highlight(KeyboardHighlight::None);
        }
        let suffix = if allow_completion {
            rows.completion(text).unwrap_or_default()
        } else {
            ""
        };
        self.windows.edit.set_completion(suffix);
        if rows_changed {
            self.replace_results(rows, selected);
        } else if old_selection != selected {
            self.windows.results.items().select(selected);
        }
        if !sync_edit {
            // 잘라내기처럼 편집기가 먼저 내용을 바꾼 경우에도 안내 문구와 자동 완성을 갱신
            win32::invalidate_control(self.edit());
        } else if !win32::window_text_eq(self.edit(), text) {
            // 같은 텍스트를 다시 넣어도 커서 위치가 바뀜
            self.replace_edit_text(text);
        }
    }

    fn replace_edit_text(&self, text: &str) {
        let edit = self.edit();
        if text.is_empty() {
            // 글자를 먼저 지우면 EDIT의 선택 위치만 0이 되고 커서는 이전 자리에 남을 수 있음
            unsafe { win32::send(edit, EM_SETSEL, 0, 0) };
            win32::set_text(edit, "");
        } else {
            win32::set_text(edit, text);
            win32::set_edit_caret_to_end(edit, text);
        }
    }

    pub(super) fn accepts_open_key(&self, hwnd: HWND, empty_input: bool) -> bool {
        hwnd == self.edit() && (self.windows.edit.just_focused.get() || empty_input)
    }

    pub(super) fn commit_text(&self, row: usize, text: &str) {
        self.windows.edit.set_completion("");
        self.replace_edit_text(text);
        self.focus_edit();
        self.windows.edit.just_focused.set(false);
        self.hide_popup(Some(row));
    }

    pub(super) fn dismiss_to_edit(&self, confirmed: Option<usize>) {
        self.focus_edit();
        self.windows.edit.just_focused.set(false);
        if self.windows.edit.has_completion() && !self.windows.edit.has_keyboard_highlight() {
            win32::invalidate_control(self.edit());
        }
        self.windows.edit.dismissed.set(true);
        self.hide_popup(confirmed);
    }

    pub(super) fn can_dismiss(&self) -> bool {
        self.open_or_pending() || self.windows.edit.has_completion()
    }

    pub(super) fn resume_completion(&self) {
        self.windows.edit.dismissed.set(false);
    }

    pub(super) fn insert_completion(&self) {
        let suffix = win32::to_wide(&self.windows.edit.suffix.borrow());
        unsafe {
            // Ctrl+Z 한 번으로 자동 완성 부분만 지울 수 있게 편집 기록에 남김
            win32::send(self.edit(), EM_REPLACESEL, 1, suffix.as_ptr() as isize);
        }
    }

    pub(super) fn focus_edit(&self) {
        let edit = self.edit();
        unsafe {
            if IsWindowVisible(edit).as_bool() && GetFocus() != edit {
                win32::focus(edit);
            }
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum PickerSuggestion {
    Row(usize),
    Inline,
}

#[cfg(test)]
mod tests;
