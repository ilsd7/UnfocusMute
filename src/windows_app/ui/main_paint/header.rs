use super::super::{
    AppWindow,
    drawing::centered_pixel_span_exact,
    geometry::{edges, inset, point},
    header_text::{self, HeaderPart},
    main_layout::{
        HEADER_STATUS_HORIZONTAL_PADDING, HEADER_STATUS_ICON_WIDTH, HEADER_TEXT_OFFSET,
        SETTINGS_ICON_SIZE, SETTINGS_TEXT_OFFSET,
    },
    shapes,
    theme::{SETTINGS_ICON_GLYPH, px},
    win32::{self, ButtonState},
};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;

impl AppWindow {
    pub(super) fn draw_status_badge(&self, draw: &DRAWITEMSTRUCT) {
        let message = draw.hwndItem == self.controls.issue_message;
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
        let normal = (palette.page, color);
        let link = palette.contrast_link(state.disabled);
        let contrast = if message {
            link
        } else {
            state.contrast(palette)
        };
        let (background, color) = contrast.unwrap_or(normal);
        let rect = draw.rcItem;
        shapes::fill(draw.hDC, &rect, background);
        let mut text = rect;
        let show_text = message || !issue_visible;
        let padding = px(HEADER_STATUS_HORIZONTAL_PADDING);
        // 오류 문구는 옆 버튼에 그리므로 그 버튼의 폭으로 아이콘 중심을 계산
        if !show_text && let Some(issue) = win32::client_rect(self.controls.issue_message) {
            text.right = text.left + issue.right;
        }
        text.left += if issue_visible {
            padding
        } else {
            px(HEADER_TEXT_OFFSET)
        };
        text.right -= padding;
        let text_colors = if issue_visible {
            link.unwrap_or(normal)
        } else {
            (background, color)
        };
        let font = &self.fonts.list;
        let status = self.status_display_text;
        let (center_twice, _) = header_text::paint(
            draw.hDC,
            font,
            status,
            text,
            text_colors,
            HeaderPart::Status { show_text },
        );
        if !message {
            let left = rect.left + padding;
            let icon = RECT {
                left,
                right: left + px(HEADER_STATUS_ICON_WIDTH),
                ..rect
            };
            self.draw_status_action_icon(
                draw.hDC,
                icon,
                center_twice,
                if contrast.is_none() && state.hovered && !issue_visible {
                    palette.text
                } else {
                    color
                },
            );
            if state.focused {
                shapes::focus_underline(draw.hDC, inset(icon, px(2), 0), color, 2);
            }
        } else if state.focused || state.hovered {
            let width = px(win32::measure_text_width(self.hwnd, font.handle(), status));
            text.right = text.right.min(text.left + width);
            shapes::focus_underline(draw.hDC, text, color, 1);
        }
    }

    fn draw_status_action_icon(
        &self,
        hdc: HDC,
        rect: RECT,
        visual_center_twice: i32,
        color: COLORREF,
    ) {
        let center_x = (rect.left + rect.right) / 2;
        let (shape_top, shape_bottom) =
            centered_pixel_span_exact(visual_center_twice, px(10).max(6));
        let shape_bottom_inclusive = shape_bottom - 1;
        let shape_center_y = (shape_top + shape_bottom_inclusive) / 2;
        if self.runtime.paused {
            let w = px(4).max(2);
            shapes::triangle(
                hdc,
                [
                    point(center_x - w, shape_top),
                    point(center_x - w, shape_bottom_inclusive),
                    point(center_x + w, shape_center_y),
                ],
                color,
                1,
            );
        } else {
            let width = px(3).max(1);
            let gap = px(1).max(1);
            for left in [center_x - gap - width, center_x + gap] {
                shapes::fill(
                    hdc,
                    &edges(left, shape_top, left + width, shape_bottom),
                    color,
                );
            }
        }
    }

    pub(super) fn draw_settings_button(&self, draw: &DRAWITEMSTRUCT) {
        let state = ButtonState::from_draw(draw);
        let content_color = if state.disabled {
            self.theme.palette.disabled_text
        } else if state.hovered && !state.focused {
            self.theme.palette.subtle_text
        } else {
            self.theme.palette.text
        };
        let (background, content_color) = state
            .contrast(&self.theme.palette)
            .unwrap_or((self.theme.palette.page, content_color));
        shapes::fill(draw.hDC, &draw.rcItem, background);
        let text_rect = RECT {
            left: draw.rcItem.left + px(SETTINGS_TEXT_OFFSET),
            ..draw.rcItem
        };
        let colors = (background, content_color);
        let (center_twice, _) = header_text::paint(
            draw.hDC,
            &self.fonts.body,
            self.strings.settings_title(),
            text_rect,
            colors,
            HeaderPart::SettingsLabel,
        );
        let icon_rect = RECT {
            right: draw.rcItem.left + px(SETTINGS_ICON_SIZE),
            ..draw.rcItem
        };
        let (_, icon_ink) = header_text::paint(
            draw.hDC,
            &self.fonts.icon,
            SETTINGS_ICON_GLYPH,
            icon_rect,
            colors,
            HeaderPart::SettingsIcon { center_twice },
        );
        if state.focused && !state.disabled {
            shapes::focus_underline(draw.hDC, icon_ink, content_color, 2);
        }
    }
}
