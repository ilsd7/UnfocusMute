mod behavior_checks;
pub(super) use behavior_checks::BehaviorChecks;

use super::checkbox::HostSurface;
use super::constants::{SS_CENTERIMAGE_STYLE, SS_NOPREFIX_STYLE, SS_OWNERDRAW_STYLE};
use super::theme::apply_native_control_theme;
use super::win32::{Command, ControlParent, set_rtl_reading, set_text};
use super::{
    choice_combo::{ChoiceCombo, ChoiceComboIds, Surface, widest_label},
    theme::{ResolvedTheme, ThemeSurface, UI_FONT_POINTS, UiFont, px, resolve_theme},
    win32,
};
use crate::config::{PreferenceUpdate, Preferences};
use crate::i18n::Language;
use crate::windows_app::error::Result;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;

pub(super) const COMBO_HEIGHT: i32 = 24;
pub(super) const CHECK_HEIGHT: i32 = 26;
pub(super) const THEME_BUTTON_SIZE: i32 = 32;
pub(super) const HEADING_HEIGHT: i32 = 22;

pub(super) struct PreferenceFormSpec {
    pub(super) surface: HostSurface,
    pub(super) columns: (i32, i32),
    pub(super) language_row: (i32, i32),
    pub(super) theme_row: (i32, i32),
    pub(super) first_check_y: i32,
    pub(super) check_step: i32,
    pub(super) combo_ids: ChoiceComboIds,
    pub(super) theme_id: i32,
    pub(super) check_ids: [i32; 3],
}

pub(super) const fn centered_top((top, height): (i32, i32), control_height: i32) -> i32 {
    top + (height - control_height) / 2
}

fn scaled_center((top, height): (i32, i32)) -> i32 {
    px(top) + px(top + height)
}

pub(super) struct PreferenceForm {
    pub(super) values: Preferences,
    pub(super) theme: ThemeSurface,
    pub(super) body_font: UiFont,
    action_font: UiFont,
    pub(super) combo: Option<ChoiceCombo>,
    pub(super) language_label: HWND,
    pub(super) theme_label: HWND,
    pub(super) theme_button: HWND,
    pub(super) checks: BehaviorChecks,
    layout: &'static PreferenceFormSpec,
}

impl PreferenceForm {
    pub(super) fn new(values: Preferences, layout: &'static PreferenceFormSpec) -> Self {
        Self {
            values,
            theme: ThemeSurface::current(),
            body_font: UiFont::new(UI_FONT_POINTS),
            action_font: UiFont::action_icon(),
            combo: None,
            language_label: HWND::default(),
            theme_label: HWND::default(),
            theme_button: HWND::default(),
            checks: BehaviorChecks::default(),
            layout,
        }
    }
    pub(super) fn create_controls(&mut self, controls: ControlParent) -> Result<()> {
        let layout = self.layout;
        let (left, right) = layout.columns;
        let theme_x = right - THEME_BUTTON_SIZE;
        let (surface, style, gap, combo_right, label_height) = match layout.surface {
            HostSurface::Page => (
                Surface::Page,
                SS_CENTERIMAGE_STYLE | SS_NOPREFIX_STYLE,
                8,
                theme_x - 8,
                COMBO_HEIGHT,
            ),
            HostSurface::Panel => (
                Surface::Panel,
                SS_OWNERDRAW_STYLE,
                12,
                right,
                HEADING_HEIGHT,
            ),
        };
        let font = self.body_font.handle();
        let labels = &Language::NATIVE_NAMES;
        let combo_width = surface.field_width(widest_label(controls.hwnd, font, labels));
        let combo_x = combo_right - combo_width;
        let combo_y = centered_top(layout.language_row, COMBO_HEIGHT);
        let strings = self.values.language.strings();

        // 스크린 리더는 콤보 상자 바로 앞에 생성한 라벨을 상자의 이름으로 읽음
        self.language_label = controls.label(
            strings.settings_language(),
            style,
            [
                left,
                centered_top((combo_y, COMBO_HEIGHT), label_height),
                combo_x - gap - left,
                label_height,
            ],
        )?;
        set_rtl_reading(self.language_label, self.values.language.is_rtl());
        self.combo = Some(unsafe {
            ChoiceCombo::create(
                controls,
                font,
                layout.combo_ids,
                [combo_x, combo_y, combo_width, COMBO_HEIGHT],
                surface,
                labels,
                self.values.language.list_index(),
            )?
        });
        if matches!(layout.surface, HostSurface::Panel) {
            self.theme_label = controls.label(
                strings.settings_theme(),
                SS_OWNERDRAW_STYLE,
                [
                    left,
                    centered_top(layout.theme_row, HEADING_HEIGHT),
                    theme_x - gap - left,
                    HEADING_HEIGHT,
                ],
            )?;
        }
        self.theme_button = controls.button(
            layout.theme_id,
            self.theme_action_label(),
            [
                theme_x,
                centered_top(layout.theme_row, THEME_BUTTON_SIZE),
                THEME_BUTTON_SIZE,
                THEME_BUTTON_SIZE,
            ],
        )?;
        self.checks = BehaviorChecks::create(
            controls,
            self.values.language,
            layout.check_ids,
            std::array::from_fn(|i| layout.first_check_y + layout.check_step * i as i32),
            left,
            right - left,
            CHECK_HEIGHT,
        )?;
        Ok(())
    }

    pub(super) fn center_header(&self, hwnd: HWND) {
        let layout = self.layout;
        let language_center = scaled_center(layout.language_row);
        let theme_center = scaled_center(layout.theme_row);
        let center = |control, axis, height| {
            let _ = win32::center_control_vertically(hwnd, control, axis, height);
        };
        if matches!(layout.surface, HostSurface::Panel) {
            center(self.theme_label, theme_center, HEADING_HEIGHT);
            center(self.language_label, language_center, HEADING_HEIGHT);
        }
        center(self.theme_button, theme_center, THEME_BUTTON_SIZE);
        if let Some(combo) = &self.combo {
            combo.center_display_vertically(hwnd, language_center, COMBO_HEIGHT);
        }
    }

    pub(super) fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let theme = &self.theme;
        if self
            .combo
            .as_ref()
            .is_some_and(|combo| combo.draw(draw, self.body_font.handle(), &theme.palette))
        {
            Some(true)
        } else if draw.CtlID == self.layout.theme_id as u32 {
            Some(win32::draw_icon_button_on(
                draw,
                self.action_font.handle(),
                theme.resolved.action_glyph(),
                &theme.palette,
                self.layout.surface.background(&theme.palette),
            ))
        } else {
            None
        }
    }

    pub(super) fn selected(&self) -> Preferences {
        self.checks.selected(self.values)
    }

    pub(super) fn sync(&mut self, hwnd: HWND, values: Preferences) -> bool {
        if self.values == values {
            return false;
        }
        self.checks.select(values);
        if self.values.theme != values.theme {
            self.values.theme = values.theme;
            self.refresh_system_theme(hwnd);
        }
        let changed_language = self.values.language != values.language;
        if changed_language {
            self.set_language(values.language);
        }
        self.values = values;
        changed_language
    }

    pub(super) fn command(&mut self, hwnd: HWND, command: Command) -> Option<PreferenceUpdate> {
        match command.id {
            id if id == self.layout.combo_ids.combo => {
                let index = self
                    .combo
                    .as_mut()?
                    .selection_change(command.notification)?;
                self.set_language(Language::ALL[index]);
                Some(PreferenceUpdate::Language(self.values.language))
            }
            id if id == self.layout.theme_id => {
                let resolved = self.theme.resolved.toggled();
                self.values.theme = resolved.preference();
                self.refresh_theme(hwnd, resolved);
                Some(PreferenceUpdate::Theme(self.values.theme))
            }
            _ => self.checks.live_update(command),
        }
    }

    fn set_language(&mut self, language: Language) {
        self.values.language = language;
        if let Some(combo) = &mut self.combo {
            combo.set_items(&Language::NATIVE_NAMES, language.list_index());
        }
        self.checks.localize(language);
        set_rtl_reading(self.language_label, language.is_rtl());
        set_text(self.language_label, language.strings().settings_language());
        if !self.theme_label.is_invalid() {
            set_text(self.theme_label, language.strings().settings_theme());
        }
        set_text(self.theme_button, self.theme_action_label());
    }
    pub(super) fn apply_theme(&self) {
        self.checks
            .handles
            .into_iter()
            .for_each(apply_native_control_theme);
        if let Some(combo) = &self.combo {
            combo.apply_native_theme();
        }
    }
    pub(super) fn refresh_system_theme(&mut self, hwnd: HWND) {
        self.refresh_theme(hwnd, resolve_theme(self.values.theme));
    }
    fn refresh_theme(&mut self, hwnd: HWND, resolved: ResolvedTheme) {
        if !self.theme.refresh_window(hwnd, resolved) {
            return;
        }
        self.apply_theme();
        set_text(self.theme_button, self.theme_action_label());
        super::win32::redraw_children(hwnd, None);
    }
    fn theme_action_label(&self) -> &'static str {
        let s = self.values.language.strings();
        match self.theme.resolved {
            ResolvedTheme::Light => s.switch_to_dark_theme(),
            ResolvedTheme::Dark => s.switch_to_light_theme(),
        }
    }
    pub(super) fn finish_controls(&self, hwnd: HWND, other: impl IntoIterator<Item = HWND>) {
        for item in other
            .into_iter()
            .chain([self.language_label])
            .chain(Some(self.theme_label).filter(|label| !label.is_invalid()))
            .chain(self.checks.handles)
        {
            win32::set_font(item, self.body_font.handle(), true);
        }
        self.checks.select(self.values);
        self.apply_theme();
        self.center_header(hwnd);
    }
}
