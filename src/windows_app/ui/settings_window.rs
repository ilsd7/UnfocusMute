mod footer;
mod links;
use super::choice_combo::ChoiceComboIds;
use super::dialog::{Dialog, DialogClass, DialogCommand, DialogIcons};
use super::drawing::ELLIPSIZED_LINE;
use super::message_dialog::{DialogOwner, IssueDialogContent};
use super::preferences::{CHECK_HEIGHT, PreferenceForm, PreferenceFormSpec};
use super::prelude::*;
use super::win32::{loword, measure_text_width, move_logical, set_text};
use crate::config::{PreferenceUpdate, Preferences, cached_config_file_path};
use footer::{FOOTER_HEIGHT, FOOTER_Y, GITHUB_PAGE_URL, SettingsFooter, WM_SETTINGS_GITHUB_HOVER};
use std::ffi::c_void;
use std::fs;
use windows::Win32::UI::Shell::ShellExecuteW;

const CLIENT_WIDTH: i32 = 428;
const CLIENT_HEIGHT: i32 = FOOTER_Y + FOOTER_HEIGHT + CARD_X;
const CARD_X: i32 = 16;
const CARD_WIDTH: i32 = CLIENT_WIDTH - CARD_X * 2;
const CARD_INSET: i32 = 16;
const CONTENT_X: i32 = CARD_X + CARD_INSET;
const CONTENT_RIGHT: i32 = CARD_X + CARD_WIDTH - CARD_INSET;
const CARD_RADIUS: i32 = 10;
const CARD_GAP: i32 = 10;

const THEME_CARD_Y: i32 = LANGUAGE_CARD_Y + LANGUAGE_CARD_HEIGHT;
const THEME_CARD_HEIGHT: i32 = 44;

const BEHAVIOR_CARD_Y: i32 = THEME_CARD_Y + THEME_CARD_HEIGHT + CARD_GAP;
const BEHAVIOR_CARD_HEIGHT: i32 = 110;
const BEHAVIOR_CHECK_IDS: [i32; 3] = [
    ID_SETTINGS_WINDOW_START_MINIMIZED,
    ID_SETTINGS_WINDOW_LAUNCH_STARTUP,
    ID_SETTINGS_WINDOW_HIDE_ON_CLOSE,
];

const LANGUAGE_CARD_Y: i32 = CARD_X;
const LANGUAGE_CARD_HEIGHT: i32 = 48;

pub(super) const FORM: PreferenceFormSpec = PreferenceFormSpec {
    surface: Surface::Panel,
    columns: (CONTENT_X, CONTENT_RIGHT),
    language_row: (LANGUAGE_CARD_Y, LANGUAGE_CARD_HEIGHT),
    theme_row: (THEME_CARD_Y, THEME_CARD_HEIGHT),
    first_check_y: BEHAVIOR_CARD_Y + 12,
    check_step: 30,
    combo_ids: ChoiceComboIds {
        frame: ID_SETTINGS_WINDOW_LANGUAGE_FRAME,
        combo: ID_SETTINGS_WINDOW_LANGUAGE,
    },
    theme_id: ID_SETTINGS_WINDOW_THEME,
    check_ids: BEHAVIOR_CHECK_IDS,
};

const _: () = {
    assert!(CONTENT_X < CONTENT_RIGHT);
    assert!(THEME_CARD_Y + THEME_CARD_HEIGHT < BEHAVIOR_CARD_Y);
    assert!(LANGUAGE_CARD_Y + LANGUAGE_CARD_HEIGHT == THEME_CARD_Y);
    assert!(LANGUAGE_CARD_Y + LANGUAGE_CARD_HEIGHT < FOOTER_Y);
    assert!(FOOTER_Y + FOOTER_HEIGHT == CLIENT_HEIGHT - CARD_X);
    assert!(
        FORM.first_check_y + FORM.check_step * 2 + CHECK_HEIGHT
            < BEHAVIOR_CARD_Y + BEHAVIOR_CARD_HEIGHT
    );
};

struct SettingsWindow {
    form: PreferenceForm,
    footer: SettingsFooter,
    done: bool,
    pending_updates: Vec<PreferenceUpdate>,
    resources: WindowResources,
}

impl SettingsWindow {
    fn create(
        controls: ControlParent,
        initial: Preferences,
        resources: WindowResources,
    ) -> Result<Self> {
        let form = PreferenceForm::create(controls, initial, &FORM)?;
        let footer = SettingsFooter::create(controls, &form)?;
        form.finish_controls(controls.hwnd, footer.handles());
        Ok(Self {
            form,
            footer,
            done: false,
            pending_updates: Vec::new(),
            resources,
        })
    }

    fn sync_preferences(&mut self, hwnd: HWND, preferences: Preferences) {
        if self.form.sync(hwnd, preferences) {
            self.refresh_text(hwnd);
        }
    }

    fn refresh_text(&mut self, hwnd: HWND) {
        let strings = self.form.values.language.strings();
        self.footer.set_hot(hwnd, &self.form, false);
        set_text(hwnd, strings.settings_title());
        self.footer.localize(hwnd, &self.form);
        self.form.center_header(hwnd);
        self.footer.redraw(hwnd);
    }

    fn draw_heading(&self, draw: &DRAWITEMSTRUCT) -> bool {
        let text = if draw.hwndItem == self.form.theme_label {
            self.form.values.language.strings().settings_theme()
        } else if draw.hwndItem == self.form.language_label {
            self.form.values.language.strings().settings_language()
        } else {
            return false;
        };

        super::shapes::fill(draw.hDC, &draw.rcItem, self.form.theme.palette.panel);
        TextPainter::new(draw.hDC, self.form.body_font.handle()).text(
            text,
            draw.rcItem,
            self.form.theme.palette.text,
            ELLIPSIZED_LINE | win32::rtl_text_format(self.form.values.language.is_rtl()),
            Some(draw.rcItem.top + draw.rcItem.bottom - 1),
        );
        true
    }

    fn paint_surface(&self, hwnd: HWND, hdc: HDC) -> bool {
        super::memory_bitmap::paint_client(hwnd, hdc, |hdc, client| {
            super::shapes::fill(hdc, &client, self.form.theme.palette.page);
            for (top, height) in [
                (LANGUAGE_CARD_Y, LANGUAGE_CARD_HEIGHT + THEME_CARD_HEIGHT),
                (BEHAVIOR_CARD_Y, BEHAVIOR_CARD_HEIGHT),
            ] {
                let bounds = edges(
                    px(CARD_X),
                    px(top),
                    px(CARD_X + CARD_WIDTH),
                    px(top + height),
                );
                let palette = &self.form.theme.palette;
                super::shapes::rounded(
                    hdc,
                    bounds,
                    px(CARD_RADIUS).max(1) * 2,
                    palette.panel,
                    palette.border,
                    PS_SOLID,
                );
            }
        })
    }
}

pub(super) fn prompt_settings(
    parent: HWND,
    resources: WindowResources,
    initial: Preferences,
    mut sync: impl FnMut(Vec<PreferenceUpdate>) -> Preferences,
) -> Result<()> {
    let class = DialogClass {
        name: SETTINGS_WINDOW_CLASS_NAME,
        cursor_error: "load settings cursor",
        create_error: "create settings window",
        default_button: None,
        icons: DialogIcons::BeforeControls,
        checkboxes: Some(FORM.surface),
    };
    class.show(
        Some(parent),
        resources,
        initial.language.strings().settings_title(),
        (CLIENT_WIDTH, CLIENT_HEIGHT),
        |controls| SettingsWindow::create(controls, initial, resources),
        |hwnd, state| {
            let updates = std::mem::take(&mut state.borrow_mut().pending_updates);
            let preferences = sync(updates);
            let mut settings = state.borrow_mut();
            settings.sync_preferences(hwnd, preferences);
            settings.done
        },
    )?;
    Ok(())
}

impl Dialog for SettingsWindow {
    fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        if self.draw_heading(draw) {
            return Some(true);
        }
        self.form
            .draw(draw)
            .or_else(|| self.footer.draw(&self.form, draw))
    }

    fn command(&mut self, hwnd: HWND, command: Command) -> DialogCommand {
        let external_action = self.external_action(hwnd, command.id);
        if command.id == IDCANCEL.0 {
            self.done = true;
        } else if let Some(update) = self.form.command(hwnd, command) {
            if matches!(update, PreferenceUpdate::Language(_)) {
                self.refresh_text(hwnd);
            }
            if self.pending_updates.is_empty() {
                // 동기로 전달된 컨트롤 알림도 다음 입력을 기다리지 않고 모달 루프에서 반영
                let _ = win32::post(hwnd, WM_NULL);
            }
            self.pending_updates.push(update);
        }
        external_action
    }

    fn theme_changed(&mut self, hwnd: HWND) {
        self.form.refresh_system_theme(hwnd);
        self.footer.invalidate_tooltip();
    }

    fn erase(&mut self, _hwnd: HWND, _dc: HDC) -> bool {
        // WM_PAINT에서 배경과 카드를 한 번에 그리므로 여기서는 배경을 지우지 않음
        true
    }

    fn control_color(&self, dc: HDC, child: HWND, is_edit: bool) -> Option<LRESULT> {
        if is_edit {
            return None;
        }
        let theme = &self.form.theme;
        let (color, background) = if child == self.footer.version {
            (theme.palette.subtle_text, theme.palette.page)
        } else {
            (theme.palette.text, theme.palette.panel)
        };
        Some(win32::static_label_color(dc, color, background))
    }

    fn handle(
        &mut self,
        hwnd: HWND,
        message: u32,
        wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Option<LRESULT> {
        match message {
            WM_SETTINGS_GITHUB_HOVER => {
                self.footer.set_hot(hwnd, &self.form, wparam.0 != 0);
                return Some(LRESULT(0));
            }
            WM_PAINT => {
                win32::with_paint(hwnd, |dc| {
                    self.paint_surface(hwnd, dc);
                });
                return Some(LRESULT(0));
            }
            WM_PRINTCLIENT if self.paint_surface(hwnd, HDC(wparam.0 as *mut c_void)) => {
                return Some(LRESULT(0));
            }
            WM_ACTIVATE if loword(wparam.0 as u32) as u32 == WA_INACTIVE => {
                self.footer.set_hot(hwnd, &self.form, false);
            }
            _ => {}
        }
        None
    }
}

#[cfg(test)]
mod tests;
