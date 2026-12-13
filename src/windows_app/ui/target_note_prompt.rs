mod edit;
use super::prelude::*;

use super::dialog::{
    BUTTON_GAP, BUTTON_HEIGHT, Dialog, DialogButtons, DialogClass, DialogCommand, DialogIcons,
    DialogSurface,
};
use super::message_dialog::DialogOwner;
use super::theme::{UI_FONT_POINTS, apply_native_control_theme};
use super::win32::set_edit_caret_to_end;
use super::win32::{set_rtl_reading, set_text, text_reads_rtl, window_text_into};
use crate::config::{MAX_TARGET_NOTE_CHARS, TargetProcess, ThemePreference};
use crate::i18n::Language;
use edit::{center_single_line_edit_in_frame, install_note_edit_ime_handler};
use std::ops::ControlFlow;
use windows::Win32::UI::Controls::{EM_SETSEL, ODT_STATIC};

const CLIENT_WIDTH: i32 = 560;
const CLIENT_HEIGHT: i32 = 208;
const MARGIN: i32 = 28;
const CONTENT_WIDTH: i32 = CLIENT_WIDTH - MARGIN * 2;
const TARGET_Y: i32 = 12;
const TARGET_HEIGHT: i32 = 30;
const DESCRIPTION_Y: i32 = 48;
const DESCRIPTION_HEIGHT: i32 = 30;
const EDIT_Y: i32 = 84;
const EDIT_HEIGHT: i32 = 34;
const BUTTON_Y: i32 = 148;
const _: () = {
    assert!(TARGET_Y + TARGET_HEIGHT <= DESCRIPTION_Y);
    assert!(DESCRIPTION_Y + DESCRIPTION_HEIGHT <= EDIT_Y);
    assert!(EDIT_Y + EDIT_HEIGHT < BUTTON_Y);
    assert!(BUTTON_Y + BUTTON_HEIGHT + MARGIN == CLIENT_HEIGHT);

    let widest_clear_end = MARGIN + 132;
    let widest_right_group_start = CLIENT_WIDTH - MARGIN - 132 - BUTTON_GAP - 150;
    assert!(widest_clear_end + BUTTON_GAP <= widest_right_group_start);
};

struct TargetNotePrompt {
    note_label: HWND,
    clear_button: HWND,
    save_button: HWND,
    outcome: ControlFlow<Option<String>>,
    language: Language,
    target_display: String,
    surface: DialogSurface,
    input_font: UiFont,
    target_font: UiFont,
    text_buffer: String,
    valid_length: bool,
    mixed_notes: bool,
    description: std::borrow::Cow<'static, str>,
}

impl TargetNotePrompt {
    fn create(
        controls: ControlParent,
        language: Language,
        theme: ThemePreference,
        (first, others): (&TargetProcess, &[TargetProcess]),
    ) -> Result<Self> {
        let mut target_display = String::new();
        first.push_identity_into(&mut target_display);
        for target in others {
            target_display.push_str(", ");
            target.push_identity_into(&mut target_display);
        }
        let mixed_notes = others.iter().any(|t| t.note != first.note);
        let strings = language.strings();
        let description: std::borrow::Cow<'static, str> = if others.is_empty() {
            strings.target_note_label().into()
        } else {
            strings
                .target_notes_group()
                .replace("{count}", &(others.len() + 1).to_string())
                .into()
        };
        let initial = if mixed_notes {
            ""
        } else {
            first.note.as_deref().unwrap_or_default()
        };
        let mut surface = DialogSurface::new(theme, UiFont::new(UI_FONT_POINTS));
        let input_font = UiFont::new(UI_FONT_POINTS + 1);
        let target_font = UiFont::new(UI_FONT_POINTS + 2);
        let target = controls.label(
            &target_display,
            if others.is_empty() && first.pid.is_some() {
                SS_OWNERDRAW_STYLE
            } else {
                SS_CENTERIMAGE_STYLE | SS_ENDELLIPSIS_STYLE | SS_NOPREFIX_STYLE
            },
            [MARGIN, TARGET_Y, CONTENT_WIDTH, TARGET_HEIGHT],
        )?;
        let note_label = controls.label(
            &description,
            WINDOW_STYLE(0),
            [MARGIN, DESCRIPTION_Y, CONTENT_WIDTH, DESCRIPTION_HEIGHT],
        )?;
        set_rtl_reading(note_label, language.is_rtl());
        let edit = surface.create_edit(
            controls,
            ID_TARGET_NOTE_EDIT,
            initial,
            WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            [MARGIN, EDIT_Y, CONTENT_WIDTH, EDIT_HEIGHT],
            0,
        )?;
        install_note_edit_ime_handler(edit)?;
        apply_native_control_theme(edit);
        let font = surface.font.handle();
        let buttons = DialogButtons::measure(
            &super::win32::TextMeasure::new(controls.hwnd, font),
            [
                (ID_TARGET_NOTE_CLEAR, strings.target_note_clear(), 132),
                (ID_TARGET_NOTE_CANCEL, strings.target_note_cancel(), 150),
                (ID_TARGET_NOTE_SAVE, strings.target_note_save(), 132),
            ],
        );
        let row = [MARGIN, BUTTON_Y, CONTENT_WIDTH, BUTTON_HEIGHT];
        let [clear_button, _, save_button] = buttons.create(controls, font, row)?;
        let mut prompt = Self {
            note_label,
            clear_button,
            save_button,
            outcome: ControlFlow::Continue(()),
            language,
            target_display,
            surface,
            input_font,
            target_font,
            text_buffer: String::new(),
            valid_length: true,
            mixed_notes,
            description,
        };
        prompt.read_note_input();
        win32::set_font(target, prompt.target_font.handle(), true);
        win32::set_font(note_label, font, true);
        win32::set_font(edit, prompt.input_font.handle(), true);
        center_single_line_edit_in_frame(
            controls.hwnd,
            prompt.surface.frame,
            edit,
            prompt.input_font.handle(),
        );
        Ok(prompt)
    }

    fn read_note_input(&mut self) -> bool {
        window_text_into(self.surface.edit, &mut self.text_buffer);
        let rtl = self.language.is_rtl();
        set_rtl_reading(self.surface.edit, text_reads_rtl(&self.text_buffer, rtl));
        // Windows 입력란은 UTF-16 단위로 길이를 세므로 메모의 글자 수는 따로 확인
        let count = self.text_buffer.chars().count();
        if count > 0 {
            self.mixed_notes = false;
        }
        let valid = count <= MAX_TARGET_NOTE_CHARS;
        let was_valid = std::mem::replace(&mut self.valid_length, valid);
        if was_valid != valid && rtl {
            set_rtl_reading(self.note_label, valid);
        }
        if !valid {
            set_text(
                self.note_label,
                &format!("{count} / {MAX_TARGET_NOTE_CHARS}"),
            );
        } else if !was_valid {
            set_text(self.note_label, &self.description);
        }
        for (button, enabled) in [
            (self.clear_button, count > 0 || self.mixed_notes),
            (self.save_button, valid && !self.mixed_notes),
        ] {
            win32::enable_control(button, enabled);
        }
        valid && !self.mixed_notes
    }
}

pub(super) fn prompt_target_note(
    owner: DialogOwner,
    targets: &[TargetProcess],
    mut save: impl FnMut(&str) -> bool,
) -> Result<()> {
    let Some(targets) = targets.split_first() else {
        return Ok(());
    };
    let class = DialogClass {
        name: TARGET_NOTE_PROMPT_CLASS_NAME,
        cursor_error: "load target note cursor",
        create_error: "create target note prompt",
        default_button: Some(ID_TARGET_NOTE_SAVE),
        icons: DialogIcons::ClassOnly,
        checkboxes: None,
    };
    class.show(
        Some(owner.hwnd),
        owner.resources,
        owner.language.strings().target_note_window_title(),
        (CLIENT_WIDTH, CLIENT_HEIGHT),
        |controls| {
            let prompt = TargetNotePrompt::create(controls, owner.language, owner.theme, targets)?;
            win32::focus(prompt.surface.edit);
            set_edit_caret_to_end(prompt.surface.edit, &prompt.text_buffer);
            Ok(prompt)
        },
        |_, state| {
            let draft = match &mut state.borrow_mut().outcome {
                ControlFlow::Continue(()) => return false,
                ControlFlow::Break(draft) => draft.take(),
            };
            if let Some(draft) = draft
                && !save(&draft)
            {
                let (label, edit) = {
                    let mut prompt = state.borrow_mut();
                    prompt.outcome = ControlFlow::Continue(());
                    (prompt.note_label, prompt.surface.edit)
                };
                set_text(label, owner.language.strings().config_save_failed());
                win32::focus(edit);
            }
            state.borrow().outcome.is_break()
        },
    )?;
    Ok(())
}

impl Dialog for TargetNotePrompt {
    fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        Some(if draw.hwndItem == self.surface.frame {
            self.surface.draw_edit_frame(draw)
        } else if draw.CtlType == ODT_STATIC {
            let colors = &self.surface.theme.palette;
            super::shapes::fill(draw.hDC, &draw.rcItem, colors.page);
            super::drawing::TextPainter::new(draw.hDC, self.target_font.handle()).process_label(
                &self.target_display,
                draw.rcItem,
                colors.text,
            );
            true
        } else {
            matches!(
                draw.CtlID as i32,
                ID_TARGET_NOTE_SAVE | ID_TARGET_NOTE_CLEAR | ID_TARGET_NOTE_CANCEL
            ) && self.surface.draw_button(draw)
        })
    }

    fn command(&mut self, _hwnd: HWND, command: Command) -> DialogCommand {
        match command.id {
            id if id == IDCANCEL.0 || id == ID_TARGET_NOTE_CANCEL => {
                self.outcome = ControlFlow::Break(None)
            }
            ID_TARGET_NOTE_EDIT if command.notification == EN_CHANGE as u16 => {
                self.read_note_input();
            }
            ID_TARGET_NOTE_SAVE if self.read_note_input() => {
                self.outcome = ControlFlow::Break(Some(std::mem::take(&mut self.text_buffer)));
            }
            ID_TARGET_NOTE_CLEAR => {
                self.mixed_notes = false;
                self.read_note_input();
                let edit = self.surface.edit;
                // WM_CLEAR에서 EN_CHANGE가 바로 돌아와 같은 대화상자를 다시 빌림
                return DialogCommand::AfterBorrow(Box::new(move || unsafe {
                    win32::send(edit, EM_SETSEL, 0, -1);
                    win32::send(edit, WM_CLEAR, 0, 0);
                    win32::focus(edit);
                }));
            }
            _ => {}
        }
        DialogCommand::Handled
    }

    fn edit_surface(&mut self) -> Option<&mut DialogSurface> {
        Some(&mut self.surface)
    }

    fn control_color(&self, dc: HDC, child: HWND, is_edit: bool) -> Option<LRESULT> {
        let colors = &self.surface.theme.palette;
        if is_edit || child == self.surface.frame {
            if is_edit {
                unsafe { SetTextColor(dc, colors.text) };
            }
            return Some(win32::control_background(dc, colors.input));
        }
        let color = if child == self.note_label {
            colors.subtle_text
        } else {
            colors.text
        };
        Some(win32::static_label_color(dc, color, colors.page))
    }
}

#[cfg(test)]
mod tests;
