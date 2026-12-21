use super::super::prelude::*;
use super::super::{
    AppWindow,
    drawing::ELLIPSIZED_LINE,
    geometry::inset,
    main_layout::{HEADER_STATUS_HORIZONTAL_PADDING, HEADER_TEXT_OFFSET},
    shapes,
    win32::ButtonState,
};

impl AppWindow {
    pub(super) fn draw_status_badge(&self, draw: &DRAWITEMSTRUCT) {
        let message = draw.hwndItem == self.header.issue_message;
        let issue_visible = self.issues.visible().is_some();
        let palette = &self.theme.palette;
        let color = if issue_visible {
            palette.status_muted
        } else if self.runtime.paused {
            palette.status_paused
        } else {
            palette.status_active
        };
        let state = ButtonState::from_draw(draw);
        let contrast = if message {
            palette.contrast_link(state.disabled)
        } else {
            state.contrast(palette)
        };
        let (background, color) = contrast.unwrap_or((palette.page, color));
        let rect = draw.rcItem;
        shapes::fill(draw.hDC, &rect, background);
        let mut text = rect;
        let padding = px(HEADER_STATUS_HORIZONTAL_PADDING);
        text.left += if issue_visible {
            padding
        } else {
            px(HEADER_TEXT_OFFSET)
        };
        text.right -= padding;
        let font = &self.fonts.list;
        let status = self.status.header;
        if message || !issue_visible {
            text = TextPainter::new(draw.hDC, font.handle()).text(
                status,
                text,
                color,
                ELLIPSIZED_LINE | DT_NOCLIP,
                Some(pixel_center_y_twice(rect)),
            );
        }
        if !message {
            let icon = RECT {
                right: rect.left + rect_size(rect).1,
                ..rect
            };
            let ink = if contrast.is_none() && state.hovered && !issue_visible {
                palette.text
            } else {
                color
            };
            let mark = shapes::play_pause(draw.hDC, icon, self.runtime.paused, background, ink);
            if state.focused {
                shapes::focus_underline(draw.hDC, inset(mark, -px(1), 0), color, 2);
            }
        } else if state.focused || state.hovered {
            shapes::focus_underline(draw.hDC, text, color, 1);
        }
    }
}
