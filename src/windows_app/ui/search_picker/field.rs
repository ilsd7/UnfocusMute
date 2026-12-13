use super::super::prelude::*;
use super::super::{
    geometry::{move_pixels, place_after, point, point_is_in_rect},
    shapes,
    theme::active_palette,
};
use super::SearchPicker;

pub(super) const ARROW_SLOT_WIDTH: i32 = 30;
const EDIT_HORIZONTAL_PADDING: i32 = 8;
const EDIT_ARROW_GAP: i32 = 3;
const EDIT_TEXT_OPTICAL_OFFSET_Y: i32 = 1;

pub(in super::super) enum SearchFieldPart {
    Edit,
    Toggle,
}

fn arrow_slot_left(frame: RECT) -> i32 {
    let width = frame.right.saturating_sub(frame.left).max(1);
    frame
        .right
        .saturating_sub(px(ARROW_SLOT_WIDTH).min(width / 2).max(1))
}

impl SearchPicker {
    pub(in super::super) fn frame_part_at(&self, point: POINT) -> Option<SearchFieldPart> {
        let frame = win32::control_rect_in_parent(self.parent, self.edit.frame)?;
        point_is_in_rect(point, frame).then(|| {
            if point.x < arrow_slot_left(frame) {
                SearchFieldPart::Edit
            } else {
                SearchFieldPart::Toggle
            }
        })
    }

    pub(in super::super) fn layout(&self, [x, y, width, height]: [i32; 4]) -> bool {
        let width = width.max(ARROW_SLOT_WIDTH + EDIT_HORIZONTAL_PADDING * 2 + 1);
        let frame_hwnd = self.edit.frame;
        if !win32::move_logical(frame_hwnd, [x, y, width, height], false) {
            return false;
        }

        let Some(frame) = win32::control_rect_in_parent(self.parent, frame_hwnd) else {
            return false;
        };
        let border = px(1).max(1);
        let button_edge_inset = px(3).max(border);
        let slot_left = arrow_slot_left(frame);
        let button_left = slot_left.saturating_add(border);
        let button_top = frame.top.saturating_add(button_edge_inset);
        let button_right = frame.right.saturating_sub(button_edge_inset);
        let button_bottom = frame.bottom.saturating_sub(button_edge_inset);

        let text_bounds = RECT {
            right: slot_left,
            ..frame
        };
        let text_rect = win32::single_line_edit_rect(
            text_bounds,
            self.text_height.get(),
            (px(EDIT_HORIZONTAL_PADDING), px(EDIT_ARROW_GAP)),
            px(EDIT_TEXT_OPTICAL_OFFSET_Y),
            px,
        );
        let edit_moved = move_pixels(self.edit.hwnd, text_rect, false);
        let button_moved = move_pixels(
            self.toggle,
            edges(button_left, button_top, button_right, button_bottom),
            false,
        );
        let frame_lowered = place_after(frame_hwnd, HWND_BOTTOM).is_ok();

        let popup_positioned = self.reposition_visible_popup();
        win32::invalidate_control(frame_hwnd);
        win32::invalidate_control(self.toggle);
        edit_moved && button_moved && frame_lowered && popup_positioned
    }

    pub(in super::super) fn draw(&self, draw: &DRAWITEMSTRUCT) -> bool {
        if self.edit.draw_frame(draw) {
            return true;
        }
        if draw.hwndItem != self.toggle {
            return false;
        }

        let state = win32::ButtonState::from_draw(draw);
        let palette = active_palette();
        let background = if state.pressed {
            palette.button_pressed
        } else if state.hovered {
            palette.button_hover
        } else {
            palette.input
        };
        let arrow_color = if state.disabled {
            palette.disabled_text
        } else {
            palette.subtle_text
        };
        let (background, arrow_color) = palette
            .contrast_button(state.pressed || state.hovered, state.disabled)
            .unwrap_or((background, arrow_color));
        shapes::fill(draw.hDC, &draw.rcItem, background);
        let offset = i32::from(state.pressed) * px(1);
        let center = point(
            (draw.rcItem.left + draw.rcItem.right) / 2 + offset,
            (draw.rcItem.top + draw.rcItem.bottom) / 2 + offset,
        );
        shapes::disclosure_chevron(draw.hDC, center, self.results.visible(), arrow_color);
        true
    }
}
