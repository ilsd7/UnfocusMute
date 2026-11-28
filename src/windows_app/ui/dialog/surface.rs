use super::super::{
    constants::SS_OWNERDRAW_STYLE,
    theme::{ThemeSurface, UiFont, apply_native_control_theme, resolve_theme},
    win32::{self, ChildClass, ControlParent},
};
use crate::{config::ThemePreference, windows_app::error::Result};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{HDC, HGDIOBJ};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::{WINDOW_STYLE, WS_TABSTOP};

pub(in crate::windows_app::ui) struct DialogSurface {
    pub(in crate::windows_app::ui) theme: ThemeSurface,
    pub(in crate::windows_app::ui) font: UiFont,
    pub(in crate::windows_app::ui) frame: HWND,
    pub(in crate::windows_app::ui) edit: HWND,
    preference: ThemePreference,
}

impl DialogSurface {
    pub(in crate::windows_app::ui) fn new(preference: ThemePreference, font: UiFont) -> Self {
        Self {
            theme: ThemeSurface::current(),
            font,
            frame: HWND::default(),
            edit: HWND::default(),
            preference,
        }
    }

    pub(in crate::windows_app::ui) fn create_edit(
        &mut self,
        controls: ControlParent,
        id: i32,
        text: &str,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
        inset: i32,
    ) -> Result<HWND> {
        let [x, y, width, height] = bounds;
        self.frame = controls.label("", SS_OWNERDRAW_STYLE, bounds)?;
        self.edit = controls.create(
            ChildClass::Edit,
            text,
            WS_TABSTOP | style,
            [x + inset, y + inset, width - 2 * inset, height - 2 * inset],
            id,
        )?;
        Ok(self.edit)
    }

    pub(in crate::windows_app::ui) fn refresh(&mut self, hwnd: HWND) {
        if self
            .theme
            .refresh_window(hwnd, resolve_theme(self.preference))
        {
            if !self.edit.is_invalid() {
                apply_native_control_theme(self.edit);
            }
            win32::redraw_children(hwnd, None);
        }
    }

    pub(in crate::windows_app::ui) fn erase(&self, hwnd: HWND, dc: HDC) -> bool {
        let Some(bounds) = win32::client_rect(hwnd).filter(|_| !dc.is_invalid()) else {
            return false;
        };
        super::super::shapes::fill(dc, &bounds, self.theme.palette.page);
        true
    }

    pub(in crate::windows_app::ui) fn draw_button(&self, draw: &DRAWITEMSTRUCT) -> bool {
        let palette = &self.theme.palette;
        win32::draw_flat_button(draw, self.font.handle(), palette)
    }

    pub(in crate::windows_app::ui) fn draw_edit_frame(&self, draw: &DRAWITEMSTRUCT) -> bool {
        let palette = &self.theme.palette;
        win32::draw_input_frame(draw, palette, palette.border)
    }
}

/// 첫 버튼은 왼쪽, 나머지 두 버튼은 오른쪽에 배치. 폭 0은 빈자리
pub(in crate::windows_app::ui) struct DialogButtons([(i32, &'static str, i32); 3]);

impl DialogButtons {
    pub(in crate::windows_app::ui) fn measure(
        measure: &win32::TextMeasure,
        specs: [(i32, &'static str, i32); 3],
    ) -> Self {
        Self(specs.map(|(id, label, limit)| {
            let width = if limit > 0 {
                (measure.width(label) + 28).clamp(80, limit)
            } else {
                0
            };
            (id, label, width)
        }))
    }

    pub(in crate::windows_app::ui) fn minimum_width(&self) -> i32 {
        let [left, middle, right] = self.0.map(|(_, _, w)| w);
        left + middle
            + right
            + BUTTON_GAP * i32::from(middle > 0)
            + 2 * BUTTON_GAP * i32::from(left > 0)
    }

    pub(in crate::windows_app::ui) fn create(
        &self,
        controls: ControlParent,
        font: HGDIOBJ,
        [x, y, width, height]: [i32; 4],
    ) -> Result<[HWND; 3]> {
        let [_, (_, _, middle_width), (_, _, right_width)] = self.0;
        let right = x + width - right_width;
        let positions = [x, right - BUTTON_GAP - middle_width, right];
        let mut handles = [HWND::default(); 3];
        for (i, (id, label, w)) in self.0.into_iter().enumerate() {
            if w > 0 {
                handles[i] = controls.button(id, label, [positions[i], y, w, height])?;
                win32::set_font(handles[i], font, true);
            }
        }
        Ok(handles)
    }
}

pub(in crate::windows_app::ui) const BUTTON_HEIGHT: i32 = 32;
pub(in crate::windows_app::ui) const BUTTON_GAP: i32 = 10;
