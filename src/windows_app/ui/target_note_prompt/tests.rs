use super::super::win32::{ChildClass, TestWindow};
use super::*;
use crate::windows_app::com::ComApartment;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::WS_DISABLED;

const NOTE_CHANGED: i32 = ID_TARGET_NOTE_EDIT | ((EN_CHANGE as i32) << 16);

pub(super) fn message_only_edit(text: &str) -> (TestWindow, HWND) {
    let window = TestWindow::new([0; 4]);
    let edit = window
        .controls
        .create(
            ChildClass::Edit,
            text,
            WS_DISABLED,
            [0; 4],
            ID_TARGET_NOTE_EDIT,
        )
        .unwrap();
    (window, edit)
}

fn message_only_note(language: Language, note: Option<&str>) -> (TestWindow, TargetNotePrompt<'_>) {
    let (window, edit) = message_only_edit(note.unwrap_or_default());
    let controls = window.controls;
    let strings = language.strings();
    let mut prompt = TargetNotePrompt::new(language, ThemePreference::Light, "game.exe", note);
    prompt.surface.edit = edit;
    prompt.note_label = controls
        .label(strings.target_note_label(), WINDOW_STYLE(0), [0; 4])
        .unwrap();
    prompt.create_actions(controls, strings).unwrap();
    (window, prompt)
}

impl TargetNotePrompt<'_> {
    fn dispatch_command(&mut self, id: i32) {
        let command = Command::from_message(WPARAM(id as usize), LPARAM(0));
        self.command(HWND::default(), command).finish();
    }

    fn enter_text(&mut self, text: &str) {
        set_text(self.surface.edit, text);
        self.dispatch_command(NOTE_CHANGED);
    }

    fn enabled_buttons(&self) -> [bool; 2] {
        [self.clear_button, self.save_button]
            .map(|button| unsafe { IsWindowEnabled(button) }.as_bool())
    }
}

#[test]
fn note_edit_and_list_follow_the_same_direction_without_moving_the_selection() {
    use super::super::{
        target_model::TargetList,
        win32::{send, window_text_eq},
    };
    use windows::Win32::UI::Controls::EM_GETSEL;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, WS_EX_RTLREADING,
    };

    let _com = ComApartment::sta().unwrap();
    let (_window, mut prompt) = message_only_note(Language::Ar, None);
    let edit = prompt.surface.edit;
    let mut config = crate::fixtures::config(&["game.exe"]);
    let mut list = TargetList::default();
    let selection = || unsafe { send(edit, EM_GETSEL, 0, 0).0 };
    for (note, language, expected) in [
        ("لعبة Minecraft", Language::En, true),
        ("Minecraft لعبة", Language::Ar, false),
        ("🎮 لعبة Minecraft", Language::En, true),
        ("🎮 Minecraft لعبة", Language::Ar, false),
        ("👩‍💻", Language::Ar, true),
        ("👩‍💻", Language::En, false),
        ("\u{093e} لعبة", Language::En, true),
        ("\u{1d167} لعبة", Language::En, true),
        ("\u{1ee00} Minecraft", Language::En, true),
        ("(123) لعبة", Language::En, true),
        ("한글 메모", Language::Ar, false),
        ("१२३", Language::Ar, true),
        ("١٢٣", Language::En, false),
        ("", Language::Ar, true),
    ] {
        prompt.language = language;
        set_text(edit, note);
        let end = note.chars().next().map_or(0, char::len_utf16);
        unsafe { send(edit, EM_SETSEL, 0, end as isize) };
        let before = selection();
        prompt.read_note_input();
        assert_eq!(selection(), before);
        assert!(window_text_eq(edit, note), "{note}");
        let style = unsafe { GetWindowLongPtrW(edit, GWL_EXSTYLE) } as u32;
        config.language = language;
        config.targets_mut()[0].note = Some(note.into());
        list.rebuild(&config);
        assert_eq!(style & WS_EX_RTLREADING.0 != 0, expected, "{note}");
        assert_eq!(list.rows[0].note_rtl, expected, "{note}");
    }
}

#[test]
fn note_buttons_follow_the_draft_length() {
    let _com = ComApartment::sta().unwrap();
    let (_window, mut prompt) = message_only_note(Language::En, None);
    let at_limit = "🎮".repeat(MAX_TARGET_NOTE_CHARS);
    let over_limit = format!("{at_limit}x");
    for (draft, can_clear, can_save) in [
        (" ", true, true),
        ("", false, true),
        (at_limit.as_str(), true, true),
        (over_limit.as_str(), true, false),
    ] {
        prompt.enter_text(draft);
        assert_eq!(prompt.enabled_buttons(), [can_clear, can_save]);
    }
    prompt.dispatch_command(ID_TARGET_NOTE_CLEAR);
    prompt.dispatch_command(NOTE_CHANGED);
    assert_eq!(prompt.enabled_buttons(), [false, true]);
}

#[test]
fn clear_edits_the_draft_and_only_save_commits_it() {
    for (initial, finish, replacement, expected) in [
        (Some("old note"), ID_TARGET_NOTE_CANCEL, "", None),
        (Some("old note"), ID_TARGET_NOTE_SAVE, "", Some("")),
        (None, ID_TARGET_NOTE_SAVE, "new note", Some("new note")),
    ] {
        let (_window, mut prompt) = message_only_note(Language::En, initial);
        assert_eq!(prompt.enabled_buttons(), [initial.is_some(), true]);
        prompt.dispatch_command(ID_TARGET_NOTE_CLEAR);
        assert!(prompt.outcome.is_continue());
        if !replacement.is_empty() {
            prompt.enter_text(replacement);
        }
        prompt.dispatch_command(finish);
        assert_eq!(
            prompt.outcome,
            ControlFlow::Break(expected.map(str::to_owned))
        );
    }
}

#[test]
fn different_notes_require_an_edit_or_an_explicit_clear_before_saving() {
    for explicit_clear in [false, true] {
        let (_window, mut prompt) = message_only_note(Language::Ko, None);
        prompt.mixed_notes = true;
        assert!(!prompt.read_note_input());
        assert_eq!(prompt.enabled_buttons(), [true, false]);
        prompt.dispatch_command(ID_TARGET_NOTE_SAVE);
        assert!(prompt.outcome.is_continue());

        if explicit_clear {
            prompt.dispatch_command(ID_TARGET_NOTE_CLEAR);
        } else {
            prompt.enter_text("new note");
            prompt.enter_text("");
        }
        assert_eq!(prompt.enabled_buttons(), [false, true]);
        prompt.dispatch_command(ID_TARGET_NOTE_SAVE);
        assert_eq!(prompt.outcome, ControlFlow::Break(Some(String::new())));
    }
}
