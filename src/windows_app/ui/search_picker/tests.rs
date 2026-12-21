use super::super::prelude::*;
use super::{KeyboardHighlight, PickerSuggestion, SearchEdit, SearchPicker};
use super::{ime_handles_key, results::ResultsList};
use win32::{TestWindow, accessible};

pub(super) const TEST_BOUNDS: [i32; 4] = [0, 0, 120, 30];

impl SearchPicker {
    pub(in super::super) fn message_only() -> (TestWindow, std::rc::Rc<Self>) {
        let parent = TestWindow::hidden(TEST_BOUNDS);
        let hwnd = parent.controls.hwnd;
        let child = |class, style| parent.child(class, WINDOW_STYLE(style), TEST_BOUNDS);
        let picker = Self {
            parent: hwnd,
            edit: SearchEdit::new(child(win32::EDIT, 0), hwnd),
            toggle: child(win32::BUTTON, BS_OWNERDRAW as u32),
            results: ResultsList::new(child(win32::LIST, 0)),
            edit_metrics: None.into(),
        }
        .attach()
        .unwrap();
        (parent, picker)
    }

    #[track_caller]
    pub(in super::super) fn assert_edit_text(&self, expected: &str) {
        let mut text = String::new();
        win32::window_text_into(self.edit(), &mut text);
        assert_eq!(text, expected);
    }
}

#[test]
fn empty_audio_hint_describes_the_edit_and_is_drawn_on_focus() {
    use crate::windows_app::com::ComApartment;
    use windows::Win32::System::Variant::VARIANT;

    let _com = ComApartment::sta().unwrap();
    let (_parent, picker) = SearchPicker::message_only();
    let edit = &picker.edit;
    let me = VARIANT::from(CHILDID_SELF as i32);
    let description = || unsafe { accessible(edit.hwnd).get_accDescription(&me) }.ok();
    let original = description();
    for language in crate::i18n::Language::ALL {
        let strings = language.strings();
        let cue = strings.process_search_placeholder();
        picker.set_placeholder(cue, Some(strings.no_audio_apps()));
        assert_eq!(
            unsafe { accessible(edit.hwnd).get_accName(&me) }
                .unwrap()
                .to_string(),
            cue
        );
        assert_eq!(description().unwrap().to_string(), strings.no_audio_apps());
        assert_eq!(edit.placeholder_text(false), cue);
        assert_eq!(edit.placeholder_text(true), strings.no_audio_apps());
    }
    let cue = edit.placeholder_text(false);
    picker.set_placeholder(cue, None);
    assert_eq!(description(), original);
    assert_eq!(edit.placeholder_text(true), cue);
}

#[test]
fn hovering_does_not_choose_a_keyboard_suggestion() {
    use crate::i18n::Language;

    let (_parent, picker) = SearchPicker::message_only();
    let choices = crate::windows_app::ui::process_choice::ProcessRows::names(
        [("game.exe", 1), ("game2.exe", 1)],
        Language::En.strings().process_count(),
    );
    picker.show_matches("", true, &choices, Some(Default::default()), None, false);
    let list = picker.results.hwnd;
    assert_eq!(
        unsafe { win32::send(list, WM_MOUSEACTIVATE, 0, 0) }.0,
        MA_NOACTIVATE as isize
    );
    unsafe { win32::send(list, WM_MOUSEMOVE, 0, 0) };
    assert_eq!(picker.selected_result_index(), Some(0));
    assert_eq!(picker.suggestion(picker.edit()), None);
    assert!(picker.move_selection(VK_DOWN));
    unsafe { win32::send(list, WM_MOUSEMOVE, 0, 0) };
    assert_eq!(picker.selected_result_index(), Some(1));
    assert_eq!(
        picker.suggestion(picker.edit()),
        Some(PickerSuggestion::Row(1))
    );
}

#[test]
fn clicking_the_edit_padding_returns_space_to_text_entry() {
    let (_parent, picker) = SearchPicker::message_only();
    win32::set_text(picker.edit(), "my app");
    picker.edit.just_focused.set(true);
    picker.edit.set_highlight(KeyboardHighlight::Browsing);
    picker.click_edit_padding();
    assert!(!picker.accepts_open_key(picker.edit(), false));
    assert!(!picker.is_browsing_results(picker.edit()));
    assert!(picker.edit.has_keyboard_highlight());
}

#[test]
fn composition_keys_bypass_picker_and_dialog_shortcuts() {
    for key in [VK_RETURN, VK_TAB, VK_DOWN] {
        let key = WPARAM(usize::from(key.0));
        assert!(ime_handles_key(WM_KEYDOWN, key, true));
        assert!(!ime_handles_key(WM_KEYDOWN, key, false));
    }
    assert!(ime_handles_key(
        WM_KEYDOWN,
        WPARAM(usize::from(VK_PROCESSKEY.0)),
        false
    ));
    assert!(!ime_handles_key(WM_PAINT, WPARAM(0), true));
}
