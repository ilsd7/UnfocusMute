use super::super::prelude::*;
use super::super::theme::{ThemeSurface, apply_native_control_theme, resolve_theme};
use super::super::{drawing, memory_bitmap::MemoryBitmap};
use crate::{config::ThemePreference, windows_app::error::Result};

pub(in super::super) struct DialogSurface {
    pub(in super::super) theme: ThemeSurface,
    pub(in super::super) font: UiFont,
    pub(in super::super) frame: HWND,
    pub(in super::super) edit: HWND,
    preference: ThemePreference,
    button_offsets: [Option<(u32, i32)>; 3],
}

impl DialogSurface {
    pub(in super::super) fn new(preference: ThemePreference, font: UiFont) -> Self {
        Self {
            theme: ThemeSurface::current(),
            font,
            frame: HWND::default(),
            edit: HWND::default(),
            preference,
            button_offsets: [None; 3],
        }
    }

    pub(in super::super) fn create_edit(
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
            win32::EDIT,
            text,
            WS_TABSTOP | style,
            [x + inset, y + inset, width - 2 * inset, height - 2 * inset],
            id,
        )?;
        Ok(self.edit)
    }

    pub(in super::super) fn refresh(&mut self, hwnd: HWND) {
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

    pub(in super::super) fn erase(&self, hwnd: HWND, dc: HDC) -> bool {
        let Some(bounds) = win32::client_rect(hwnd).filter(|_| !dc.is_invalid()) else {
            return false;
        };
        super::super::shapes::fill(dc, &bounds, self.theme.palette.page);
        true
    }

    pub(in super::super) fn draw_button(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let &(_, offset) = self
            .button_offsets
            .iter()
            .flatten()
            .find(|(id, _)| *id == draw.CtlID)?;
        Some(win32::draw_flat_button_with_offset(
            draw,
            self.font.handle(),
            &self.theme.palette,
            offset,
        ))
    }

    // 아랍어는 글자에 따라 기준선 아래로 내려가는 폭이 달라 버튼을 만들 때 문구별로 세로 중심을 측정
    fn button_offset_twice(&self, label: &str, (width, height): (i32, i32)) -> Option<i32> {
        let mut mask = MemoryBitmap::new(HDC::default(), width, height)?;
        let palette = &self.theme.palette;
        mask.pixels().fill(palette.button.0.swap_bytes() >> 8);
        let center = height - 1;
        TextPainter::new(mask.dc(), self.font.handle()).text(
            label,
            edges(0, 0, width, height),
            palette.text,
            drawing::CENTERED_TEXT,
            Some(center),
        );
        let ink = drawing::visible_ink(palette.text, palette.button);
        let width = width as usize;
        Some(center - drawing::text_ink_center_twice(mask.pixels(), width, 0..width, ink)?)
    }

    pub(in super::super) fn draw_edit_frame(&self, draw: &DRAWITEMSTRUCT) -> bool {
        let palette = &self.theme.palette;
        win32::draw_input_frame(draw, palette, palette.border)
    }
}

/// 첫 버튼은 왼쪽, 나머지 두 버튼은 오른쪽에 배치. 폭 0은 빈자리
pub(in super::super) struct DialogButtons([(i32, &'static str, i32); 3]);

impl DialogButtons {
    pub(in super::super) fn measure(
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

    pub(in super::super) fn minimum_width(&self) -> i32 {
        let [left, middle, right] = self.0.map(|(_, _, w)| w);
        left + middle
            + right
            + BUTTON_GAP * i32::from(middle > 0)
            + 2 * BUTTON_GAP * i32::from(left > 0)
    }

    pub(in super::super) fn create(
        &self,
        controls: ControlParent,
        surface: &mut DialogSurface,
        [x, y, width, height]: [i32; 4],
        rtl: bool,
    ) -> Result<[HWND; 3]> {
        let [_, (_, _, middle_width), (_, _, right_width)] = self.0;
        let right = x + width - right_width;
        let positions = [x, right - BUTTON_GAP - middle_width, right];
        let mut handles = [HWND::default(); 3];
        for (i, (id, label, w)) in self.0.into_iter().enumerate() {
            if w > 0 {
                handles[i] = controls.button(id, label, [positions[i], y, w, height])?;
                let offset = if rtl {
                    win32::client_rect(handles[i])
                        .and_then(|rect| surface.button_offset_twice(label, rect_size(rect)))
                        .unwrap_or_default()
                } else {
                    0
                };
                surface.button_offsets[i] = Some((id as u32, offset));
                win32::set_font(handles[i], surface.font.handle(), true);
            }
        }
        Ok(handles)
    }
}

pub(in super::super) const BUTTON_HEIGHT: i32 = 32;
pub(in super::super) const BUTTON_GAP: i32 = 10;
