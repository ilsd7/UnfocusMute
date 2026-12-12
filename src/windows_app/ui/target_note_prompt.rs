mod edit;

use super::constants::{
    ID_TARGET_NOTE_CANCEL, ID_TARGET_NOTE_CLEAR, ID_TARGET_NOTE_EDIT, ID_TARGET_NOTE_SAVE,
    SS_CENTERIMAGE_STYLE, SS_ENDELLIPSIS_STYLE, SS_NOPREFIX_STYLE, SS_OWNERDRAW_STYLE,
    TARGET_NOTE_PROMPT_CLASS_NAME,
};
use super::dialog::{
    BUTTON_GAP, BUTTON_HEIGHT, Command, Dialog, DialogButtons, DialogClass, DialogCommand,
    DialogIcons, DialogSurface, run_dialog,
};
use super::message_dialog::DialogOwner;
use super::theme::{UI_FONT_POINTS, UiFont, apply_native_control_theme};
use super::win32::ControlParent;
use super::win32::set_edit_caret_to_end;
use super::win32::{set_rtl_reading, set_text, text_reads_rtl, window_text_into};
use crate::config::{MAX_TARGET_NOTE_CHARS, TargetProcess, ThemePreference};
use crate::i18n::{Language, Strings};
use crate::windows_app::error::Result;
use edit::{center_single_line_edit_in_frame, install_note_edit_ime_handler};
use std::{cell::RefCell, ops::ControlFlow};
use windows::Win32::Foundation::{HWND, LRESULT};
use windows::Win32::Graphics::Gdi::{HDC, SetTextColor};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, EM_SETSEL, ODT_STATIC};
use windows::Win32::UI::WindowsAndMessaging::{
    EN_CHANGE, ES_AUTOHSCROLL, IDCANCEL, WINDOW_STYLE, WM_CLEAR,
};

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

pub(super) struct TargetNoteDialogRequest {
    pub(super) owner: DialogOwner,
    pub(super) targets: Vec<TargetProcess>,
}

impl TargetNoteDialogRequest {
    pub(super) fn new(owner: DialogOwner, targets: Vec<TargetProcess>) -> Self {
        Self { owner, targets }
    }
}

struct TargetNotePrompt<'a> {
    note_label: HWND,
    clear_button: HWND,
    save_button: HWND,
    outcome: ControlFlow<Option<String>>,
    language: Language,
    target_display: &'a str,
    single_pid: bool,
    current_note: Option<&'a str>,
    surface: DialogSurface,
    input_font: UiFont,
    target_font: UiFont,
    text_buffer: String,
    valid_length: bool,
    mixed_notes: bool,
    description: std::borrow::Cow<'static, str>,
}

impl<'a> TargetNotePrompt<'a> {
    fn new(
        language: Language,
        theme_preference: ThemePreference,
        target_display: &'a str,
        current_note: Option<&'a str>,
    ) -> Self {
        Self {
            note_label: HWND::default(),
            clear_button: HWND::default(),
            save_button: HWND::default(),
            outcome: ControlFlow::Continue(()),
            language,
            target_display,
            single_pid: false,
            current_note,
            surface: DialogSurface::new(theme_preference, UiFont::new(UI_FONT_POINTS)),
            input_font: UiFont::new(UI_FONT_POINTS + 1),
            target_font: UiFont::new(UI_FONT_POINTS + 2),
            text_buffer: String::new(),
            valid_length: true,
            mixed_notes: false,
            description: language.strings().target_note_label().into(),
        }
    }

    fn create_actions(&mut self, controls: ControlParent, strings: &'static Strings) -> Result<()> {
        let font = self.surface.font.handle();
        let buttons = DialogButtons::measure(
            &super::win32::TextMeasure::new(controls.hwnd, font),
            [
                (ID_TARGET_NOTE_CLEAR, strings.target_note_clear(), 132),
                (ID_TARGET_NOTE_CANCEL, strings.target_note_cancel(), 150),
                (ID_TARGET_NOTE_SAVE, strings.target_note_save(), 132),
            ],
        );
        let row = [MARGIN, BUTTON_Y, CONTENT_WIDTH, BUTTON_HEIGHT];
        [self.clear_button, _, self.save_button] = buttons.create(controls, font, row)?;
        self.read_note_input();
        Ok(())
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
            if !button.is_invalid() {
                super::win32::enable_control(button, enabled);
            }
        }
        valid && !self.mixed_notes
    }
}

pub(super) unsafe fn prompt_target_note(
    request: &TargetNoteDialogRequest,
    mut save: impl FnMut(&str) -> std::result::Result<(), &'static str>,
) -> Result<()> {
    let mut display_name = String::new();
    let Some(first) = request.targets.first() else {
        return Ok(());
    };
    for target in &request.targets {
        if !display_name.is_empty() {
            display_name.push_str(", ");
        }
        target.push_identity_into(&mut display_name);
    }
    let mixed = request.targets.iter().any(|t| t.note != first.note);
    let mut prompt = TargetNotePrompt::new(
        request.owner.language,
        request.owner.theme,
        &display_name,
        if mixed { None } else { first.note.as_deref() },
    );
    prompt.mixed_notes = mixed;
    let count = request.targets.len();
    prompt.single_pid = count == 1 && first.pid.is_some();
    if count > 1 {
        let label = request.owner.language.strings().target_notes_group();
        prompt.description = label.replace("{count}", &count.to_string()).into();
    }
    let state = RefCell::new(prompt);
    let client = (CLIENT_WIDTH, CLIENT_HEIGHT);
    run_dialog(
        &state,
        Some(request.owner.hwnd),
        request.owner.resources,
        request.owner.language.strings().target_note_window_title(),
        client,
        &mut |_| {
            let draft = match &mut state.borrow_mut().outcome {
                ControlFlow::Continue(()) => return false,
                ControlFlow::Break(draft) => draft.take(),
            };
            if let Some(draft) = draft
                && let Err(hint) = save(&draft)
            {
                let (label, edit) = {
                    let mut prompt = state.borrow_mut();
                    prompt.outcome = ControlFlow::Continue(());
                    (prompt.note_label, prompt.surface.edit)
                };
                set_text(label, hint);
                super::win32::focus(edit);
            }
            state.borrow().outcome.is_break()
        },
    )
}

impl Dialog for TargetNotePrompt<'_> {
    fn class(&self) -> DialogClass {
        DialogClass {
            name: TARGET_NOTE_PROMPT_CLASS_NAME,
            cursor_error: "load target note cursor",
            create_error: "create target note prompt",
            default_button: Some(ID_TARGET_NOTE_SAVE),
            icons: DialogIcons::ClassOnly,
            checkboxes: None,
        }
    }

    unsafe fn create_controls(&mut self, controls: ControlParent) -> Result<()> {
        let hwnd = controls.hwnd;
        let strings = self.language.strings();
        let note = self.current_note.unwrap_or_default();

        let target = controls.label(
            self.target_display,
            if self.single_pid {
                SS_OWNERDRAW_STYLE
            } else {
                SS_CENTERIMAGE_STYLE | SS_ENDELLIPSIS_STYLE | SS_NOPREFIX_STYLE
            },
            [MARGIN, TARGET_Y, CONTENT_WIDTH, TARGET_HEIGHT],
        )?;
        self.note_label = controls.label(
            &self.description,
            WINDOW_STYLE(0),
            [MARGIN, DESCRIPTION_Y, CONTENT_WIDTH, DESCRIPTION_HEIGHT],
        )?;
        set_rtl_reading(self.note_label, self.language.is_rtl());
        let edit = self.surface.create_edit(
            controls,
            ID_TARGET_NOTE_EDIT,
            note,
            WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            [MARGIN, EDIT_Y, CONTENT_WIDTH, EDIT_HEIGHT],
            0,
        )?;
        install_note_edit_ime_handler(edit)?;
        apply_native_control_theme(edit);
        self.create_actions(controls, strings)?;
        super::win32::set_font(target, self.target_font.handle(), true);
        super::win32::set_font(self.note_label, self.surface.font.handle(), true);
        super::win32::set_font(edit, self.input_font.handle(), true);
        center_single_line_edit_in_frame(hwnd, self.surface.frame, edit, self.input_font.handle());
        super::win32::focus(edit);
        set_edit_caret_to_end(edit, note);
        Ok(())
    }

    fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        Some(if draw.hwndItem == self.surface.frame {
            self.surface.draw_edit_frame(draw)
        } else if draw.CtlType == ODT_STATIC {
            let colors = &self.surface.theme.palette;
            super::shapes::fill(draw.hDC, &draw.rcItem, colors.page);
            super::drawing::TextPainter::new(draw.hDC, self.target_font.handle()).process_label(
                self.target_display,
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
                    super::win32::send(edit, EM_SETSEL, 0, -1);
                    super::win32::send(edit, WM_CLEAR, 0, 0);
                    super::win32::focus(edit);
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
            return Some(super::win32::control_background(dc, colors.input));
        }
        let color = if child == self.note_label {
            colors.subtle_text
        } else {
            colors.text
        };
        Some(super::win32::static_label_color(dc, color, colors.page))
    }
}

#[cfg(test)]
mod tests;
