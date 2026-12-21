mod behavior_checks;
use super::drawing::ELLIPSIZED_LINE;
use super::prelude::*;
pub(super) use behavior_checks::BehaviorChecks;

use super::theme::apply_native_control_theme;
use super::win32::{set_rtl_reading, set_text};
use super::{
    choice_combo::{ChoiceCombo, ChoiceComboIds, Surface, widest_label},
    theme::{ResolvedTheme, ThemeSurface, UI_FONT_POINTS, UiFont, resolve_theme},
};
use crate::config::{PreferenceUpdate, Preferences};
use crate::i18n::Language;

pub(super) const COMBO_HEIGHT: i32 = 24;
pub(super) const CHECK_HEIGHT: i32 = 26;
pub(super) const HEADING_HEIGHT: i32 = 22;

pub(super) struct PreferenceFormSpec {
    pub(super) surface: Surface,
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
    pub(super) combo: ChoiceCombo,
    language_label: HWND,
    theme_label: HWND,
    theme_button: HWND,
    pub(super) checks: BehaviorChecks,
    layout: &'static PreferenceFormSpec,
}

impl ResolvedTheme {
    fn action_label(self, language: Language) -> &'static str {
        let strings = language.strings();
        match self {
            Self::Light => strings.switch_to_dark_theme(),
            Self::Dark => strings.switch_to_light_theme(),
        }
    }
}

impl PreferenceForm {
    pub(super) fn create(
        controls: ControlParent,
        values: Preferences,
        layout: &'static PreferenceFormSpec,
    ) -> Result<Self> {
        let (left, right) = layout.columns;
        let theme_x = right - ICON_BUTTON_SIZE;
        let surface = layout.surface;
        let panel = surface == Surface::Panel;
        let combo_right = if panel { right } else { theme_x - 8 };
        let heading = |text, row, end| {
            let gap = if panel { 12 } else { 8 };
            let top = centered_top(row, HEADING_HEIGHT);
            controls.label(
                text,
                SS_OWNERDRAW_STYLE,
                [left, top, end - gap - left, HEADING_HEIGHT],
            )
        };
        let theme = ThemeSurface::current();
        let body_font = UiFont::new(UI_FONT_POINTS);
        let font = body_font.handle();
        let labels = &Language::NATIVE_NAMES;
        let combo_width = surface.field_width(widest_label(controls.hwnd, font, labels));
        let combo_x = combo_right - combo_width;
        let combo_y = centered_top(layout.language_row, COMBO_HEIGHT);
        let strings = values.language.strings();

        // 스크린 리더는 콤보 상자 바로 앞에 생성한 라벨을 상자의 이름으로 읽음
        let language_label = heading(
            strings.settings_language(),
            (combo_y, COMBO_HEIGHT),
            combo_x,
        )?;
        set_rtl_reading(language_label, values.language.is_rtl());
        let combo = ChoiceCombo::create(
            controls,
            font,
            layout.combo_ids,
            [combo_x, combo_y, combo_width, COMBO_HEIGHT],
            surface,
            labels,
            values.language.list_index(),
        )?;
        let theme_label = if panel {
            heading(strings.settings_theme(), layout.theme_row, theme_x)?
        } else {
            HWND::default()
        };
        let side = ICON_BUTTON_SIZE;
        let bounds = [theme_x, centered_top(layout.theme_row, side), side, side];
        let label = theme.resolved.action_label(values.language);
        let theme_button = controls.button(layout.theme_id, label, bounds)?;
        let check = [left, layout.first_check_y, right - left, CHECK_HEIGHT];
        let checks = BehaviorChecks::create(
            controls,
            values.language,
            layout.check_ids,
            check,
            layout.check_step,
        )?;
        Ok(Self {
            values,
            theme,
            body_font,
            action_font: UiFont::action_icon(),
            combo,
            language_label,
            theme_label,
            theme_button,
            checks,
            layout,
        })
    }

    pub(super) fn center_header(&self, hwnd: HWND) {
        let layout = self.layout;
        let language_center = scaled_center(layout.language_row);
        let theme_center = scaled_center(layout.theme_row);
        let center = |control, axis, height| {
            let _ = win32::center_control_vertically(hwnd, control, axis, height);
        };
        if !self.theme_label.is_invalid() {
            center(self.theme_label, theme_center, HEADING_HEIGHT);
        }
        center(self.language_label, language_center, HEADING_HEIGHT);
        center(self.theme_button, theme_center, ICON_BUTTON_SIZE);
        self.combo
            .center_display_vertically(hwnd, language_center, COMBO_HEIGHT);
    }

    pub(super) fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let theme = &self.theme;
        let font = self.body_font.handle();
        let background = self.layout.surface.background(&theme.palette);
        if draw.hwndItem == self.language_label || draw.hwndItem == self.theme_label {
            let rect = draw.rcItem;
            super::shapes::fill(draw.hDC, &rect, background);
            win32::with_window_text(draw.hwndItem, |label| {
                TextPainter::new(draw.hDC, font).wide(
                    label,
                    rect,
                    theme.palette.text,
                    ELLIPSIZED_LINE | win32::rtl_text_format(self.values.language.is_rtl()),
                    Some(pixel_center_y_twice(rect)),
                );
            });
            Some(true)
        } else if self.combo.draw(draw, font, &theme.palette) {
            Some(true)
        } else if draw.CtlID == self.layout.theme_id as u32 {
            Some(win32::draw_icon_button_on(
                draw,
                self.action_font.handle(),
                theme.resolved.action_glyph(),
                &theme.palette,
                background,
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
                let index = self.combo.selection_change(command.notification)?;
                self.set_language(Language::ALL[index]);
                Some(PreferenceUpdate::Language(self.values.language))
            }
            id if id == self.layout.theme_id => {
                let resolved = self.theme.resolved.toggled();
                self.values.theme = resolved.preference();
                self.refresh_theme(hwnd, resolved);
                Some(PreferenceUpdate::Theme(self.values.theme))
            }
            _ => self.checks.click(command, &mut self.values),
        }
    }

    fn set_language(&mut self, language: Language) {
        self.values.language = language;
        self.combo
            .set_items(&Language::NATIVE_NAMES, language.list_index());
        self.checks.localize(language);
        set_rtl_reading(self.language_label, language.is_rtl());
        set_text(self.language_label, language.strings().settings_language());
        if !self.theme_label.is_invalid() {
            set_text(self.theme_label, language.strings().settings_theme());
        }
        set_text(
            self.theme_button,
            self.theme.resolved.action_label(self.values.language),
        );
    }
    pub(super) fn apply_theme(&self) {
        self.checks
            .handles
            .into_iter()
            .for_each(apply_native_control_theme);
        self.combo.apply_native_theme();
    }
    pub(super) fn refresh_system_theme(&mut self, hwnd: HWND) {
        self.refresh_theme(hwnd, resolve_theme(self.values.theme));
    }
    fn refresh_theme(&mut self, hwnd: HWND, resolved: ResolvedTheme) {
        if !self.theme.refresh_window(hwnd, resolved) {
            return;
        }
        self.apply_theme();
        set_text(
            self.theme_button,
            self.theme.resolved.action_label(self.values.language),
        );
        win32::redraw_children(hwnd, None);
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
