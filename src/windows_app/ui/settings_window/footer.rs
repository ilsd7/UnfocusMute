use super::*;
use crate::windows_app::ui::{drawing::ELLIPSIZED_LINE, geometry::inset, shapes, win32};

pub(super) const GITHUB_PAGE_URL: &str = "https://github.com/ilsd7/UnfocusMute";

pub(super) const FOOTER_Y: i32 = BEHAVIOR_CARD_Y + BEHAVIOR_CARD_HEIGHT + CARD_GAP;
pub(super) const FOOTER_HEIGHT: i32 = 32;
pub(super) const FOOTER_ACTION_PADDING: i32 = 8;
pub(super) const FOOTER_GAP: i32 = 8;
pub(super) const FOOTER_LEFT: i32 = CONTENT_X - FOOTER_ACTION_PADDING;
const GITHUB_TOOLTIP_HEIGHT: i32 = 24;
const GITHUB_TOOLTIP_X_PADDING: i32 = 8;
const GITHUB_TOOLTIP_Y_GAP: i32 = 6;
const APP_VERSION_TEXT: &str = concat!("\u{200e}v", env!("CARGO_PKG_VERSION"));
pub(super) const WM_SETTINGS_GITHUB_HOVER: u32 = WM_APP + 41;

pub(super) struct SettingsInfoLayout {
    pub(super) folder: [i32; 4],
    pub(super) github: [i32; 4],
    pub(super) version: [i32; 4],
}

pub(super) fn calculate_info_layout(
    folder_text: i32,
    github_text: i32,
    version_text: i32,
) -> SettingsInfoLayout {
    let version_width = version_text + 2;
    let version_x = CONTENT_RIGHT - version_width;
    let action_insets = 2 * FOOTER_ACTION_PADDING;
    let github_width = github_text + action_insets;
    let folder_width = folder_text + action_insets;
    let available = version_x - FOOTER_LEFT - github_width;
    let gap = ((available - folder_width) / 2).clamp(FOOTER_GAP / 2, FOOTER_GAP);
    let folder_width = folder_width.min(available - 2 * gap).max(1);
    let github_x = FOOTER_LEFT + folder_width + gap;
    let bounds = |x, width| [x, FOOTER_Y, width, FOOTER_HEIGHT];
    SettingsInfoLayout {
        folder: bounds(FOOTER_LEFT, folder_width),
        github: bounds(github_x, github_width),
        version: bounds(version_x, version_width),
    }
}

#[derive(Default)]
pub(super) struct SettingsFooter {
    pub(super) folder: HWND,
    pub(super) github: HWND,
    tooltip: HWND,
    pub(super) version: HWND,
    hot: bool,
}

impl SettingsFooter {
    pub(super) fn create(controls: ControlParent, form: &PreferenceForm) -> Result<Self> {
        let hwnd = controls.hwnd;
        let (folder_label, github_label) = Self::action_captions(form);
        let bounds = Self::layout(hwnd, form, (folder_label, github_label));
        let folder =
            controls.button(ID_SETTINGS_WINDOW_OPEN_CONFIG, folder_label, bounds.folder)?;
        let github = controls.create(
            win32::BUTTON,
            github_label,
            WS_TABSTOP | WINDOW_STYLE(windows::Win32::UI::WindowsAndMessaging::BS_OWNERDRAW as u32),
            bounds.github,
            ID_SETTINGS_WINDOW_GITHUB,
        )?;
        unsafe {
            win32::Hover::<WM_SETTINGS_GITHUB_HOVER>::attach_subclass(github, hwnd.0 as usize, 0)
        }
        .context("install GitHub link hover handler")?;
        let tooltip = controls
            .popup(
                win32::LABEL,
                Some(GITHUB_PAGE_URL),
                SS_OWNERDRAW_STYLE,
                [0; 4],
            )
            .context("create settings tooltip")?;
        let version = controls.label(APP_VERSION_TEXT, SS_OWNERDRAW_STYLE, bounds.version)?;

        Ok(Self {
            folder,
            github,
            tooltip,
            version,
            hot: false,
        })
    }

    pub(super) fn handles(&self) -> [HWND; 4] {
        [self.folder, self.github, self.tooltip, self.version]
    }

    fn action_captions(form: &PreferenceForm) -> (&'static str, &'static str) {
        let strings = form.values.language.strings();
        (strings.open_config(), strings.github_repository())
    }

    fn layout(
        hwnd: HWND,
        form: &PreferenceForm,
        (folder, github): (&str, &str),
    ) -> SettingsInfoLayout {
        let font = form.body_font.handle();
        let [folder, github, version] = {
            let measure = win32::TextMeasure::new(hwnd, font);
            [folder, github, APP_VERSION_TEXT].map(|label| measure.width(label))
        };
        calculate_info_layout(folder, github, version)
    }

    pub(super) fn localize(&self, hwnd: HWND, form: &PreferenceForm) {
        let (folder, github) = Self::action_captions(form);
        set_text(self.folder, folder);
        set_text(self.github, github);
        let layout = Self::layout(hwnd, form, (folder, github));
        for (control, bounds) in [
            (self.folder, layout.folder),
            (self.github, layout.github),
            (self.version, layout.version),
        ] {
            move_logical(control, bounds, true);
        }
    }

    pub(super) fn redraw(&self, hwnd: HWND) {
        let rect = edges(
            px(CARD_X),
            px(FOOTER_Y),
            px(CARD_X + CARD_WIDTH),
            px(FOOTER_Y + FOOTER_HEIGHT),
        );
        win32::redraw_children(hwnd, Some(&rect));
    }

    pub(super) fn set_hot(&mut self, hwnd: HWND, form: &PreferenceForm, hot: bool) {
        if self.hot != hot {
            self.hot = hot;
            win32::redraw(self.github, None, RDW_INVALIDATE);
            if hot {
                self.show_github_tooltip(hwnd, form);
            } else {
                win32::show_control(self.tooltip, false);
            }
        }
    }

    pub(super) fn invalidate_tooltip(&self) {
        if !self.tooltip.is_invalid() {
            win32::invalidate_control(self.tooltip);
        }
    }

    fn show_github_tooltip(&self, hwnd: HWND, form: &PreferenceForm) {
        if self.tooltip.0.is_null() {
            return;
        }

        let width = px(
            (measure_text_width(hwnd, form.body_font.handle(), GITHUB_PAGE_URL)
                + GITHUB_TOOLTIP_X_PADDING * 2)
                .max(1),
        );
        let height = px(GITHUB_TOOLTIP_HEIGHT);
        let (x, y) = win32::window_rect(self.github).map_or((0, 0), |rect| {
            (
                (rect.left + rect.right - width) / 2,
                rect.top - height - px(GITHUB_TOOLTIP_Y_GAP),
            )
        });
        shapes::popup::Edge::Plain.clip(self.tooltip, edges(0, 0, width, height), false);
        let _ = super::super::geometry::position_pixels(
            self.tooltip,
            [x, y, width, height],
            Some(HWND_TOP),
            SWP_SHOWWINDOW,
        );
    }

    fn draw_github_tooltip(&self, form: &PreferenceForm, draw: &DRAWITEMSTRUCT) -> bool {
        shapes::fill(draw.hDC, &draw.rcItem, form.theme.palette.panel);
        shapes::popup::Edge::Plain.paint(draw.hDC, draw.rcItem, &form.theme.palette);

        let text_rect = edges(
            draw.rcItem.left + px(GITHUB_TOOLTIP_X_PADDING),
            draw.rcItem.top,
            draw.rcItem.right - px(GITHUB_TOOLTIP_X_PADDING),
            draw.rcItem.bottom,
        );
        TextPainter::new(draw.hDC, form.body_font.handle()).text(
            GITHUB_PAGE_URL,
            text_rect,
            form.theme.palette.text,
            ELLIPSIZED_LINE,
            Some(pixel_center_y_twice(text_rect)),
        );
        true
    }

    pub(super) fn draw(&self, form: &PreferenceForm, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let is_folder = draw.hwndItem == self.folder;
        let is_version = draw.hwndItem == self.version;
        let (folder, github) = Self::action_captions(form);
        let (label, hover) = if is_folder {
            (
                folder,
                win32::control_is_hovered(draw.hwndItem, draw.hwndItem),
            )
        } else if draw.hwndItem == self.github {
            (github, self.hot)
        } else if is_version {
            (APP_VERSION_TEXT, false)
        } else {
            return (draw.hwndItem == self.tooltip).then(|| self.draw_github_tooltip(form, draw));
        };
        let state = win32::ButtonState::with_hover(draw, hover);
        let palette = &form.theme.palette;
        let contrast = if is_folder {
            state.contrast(palette)
        } else if is_version {
            None
        } else {
            palette.contrast_link(state.disabled)
        };
        let color = if let Some((_, ink)) = contrast {
            ink
        } else if state.disabled || is_version {
            palette.subtle_text
        } else if is_folder {
            palette.text
        } else if state.highlighted() {
            palette.link_hover
        } else {
            palette.link
        };
        if is_folder && (contrast.is_some() || state.hovered || state.pressed) {
            let fill = contrast.map_or(state.fill(palette, palette.input), |(bg, _)| bg);
            let border = contrast.is_none().then_some(palette.border);
            shapes::smooth_rounded(draw.hDC, draw.rcItem, px(8), palette.page, fill, border);
        } else {
            shapes::fill(draw.hDC, &draw.rcItem, palette.page);
        }
        let (text_rect, align) = if is_version {
            (draw.rcItem, DT_RIGHT)
        } else {
            let rtl = win32::rtl_text_format(form.values.language.is_rtl());
            (inset(draw.rcItem, px(4), px(4)), DT_CENTER | rtl)
        };
        let ink = TextPainter::new(draw.hDC, form.body_font.handle()).text(
            label,
            text_rect,
            color,
            align | ELLIPSIZED_LINE,
            Some(pixel_center_y_twice(text_rect)),
        );
        if !is_version && (state.focused || state.pressed) {
            shapes::focus_underline(draw.hDC, ink, color, 1);
        }
        Some(true)
    }
}
