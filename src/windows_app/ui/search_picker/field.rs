use super::super::prelude::*;
use super::super::{
    geometry::{inset, move_pixels, place_after, point_is_in_rect},
    shapes,
    theme::active_palette,
};
use super::SearchPicker;

pub(super) const ARROW_SLOT_WIDTH: i32 = 30;
const EDIT_HORIZONTAL_PADDING: i32 = 8;
const EDIT_ARROW_GAP: i32 = 3;

pub(in super::super) enum SearchFieldPart {
    Edit,
    Toggle,
}

fn separator_span(frame: RECT) -> std::ops::Range<i32> {
    let width = frame.right.saturating_sub(frame.left).max(1);
    let left = frame
        .right
        .saturating_sub(px(ARROW_SLOT_WIDTH).min(width / 2).max(1));
    left..left.saturating_add(px(1).max(1))
}

impl SearchPicker {
    pub(in super::super) fn frame_part_at(&self, point: POINT) -> Option<SearchFieldPart> {
        let frame = win32::control_rect_in_parent(self.parent, self.edit.frame)?;
        point_is_in_rect(point, frame).then(|| {
            if point.x < separator_span(frame).start {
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
        let separator = separator_span(frame);
        let slot = edges(separator.start, frame.top, frame.right, frame.bottom);
        let button = inset(slot, px(3), px(3));

        let text_bounds = RECT {
            right: separator.start,
            ..frame
        };
        let text_rect = win32::single_line_edit_rect(
            text_bounds,
            self.edit_metrics.get(),
            (px(EDIT_HORIZONTAL_PADDING), px(EDIT_ARROW_GAP)),
            px,
        );
        let edit_moved = move_pixels(self.edit.hwnd, text_rect, false);
        let button_moved = move_pixels(self.toggle, button, false);
        let frame_lowered = place_after(frame_hwnd, HWND_BOTTOM).is_ok();

        let popup_positioned = self.reposition_visible_popup();
        win32::invalidate_control(frame_hwnd);
        win32::invalidate_control(self.toggle);
        edit_moved && button_moved && frame_lowered && popup_positioned
    }

    fn toggle_hovered(&self) -> bool {
        win32::control_is_hovered(self.toggle, self.edit.frame)
    }

    fn draw_frame(&self, draw: &DRAWITEMSTRUCT) {
        let palette = active_palette();
        let focused = unsafe { GetFocus() } == self.edit.hwnd;
        let hovered = self.toggle_hovered() && unsafe { IsWindowEnabled(self.toggle) }.as_bool();
        win32::draw_input_frame(draw, &palette, palette.input_border(focused, hovered));

        let line = separator_span(draw.rcItem);
        shapes::divider(
            draw.hDC,
            point(line.end, draw.rcItem.top + px(6)),
            point(line.end, draw.rcItem.bottom - px(6)),
            palette.input,
            palette.border,
        );
        if focused && let Some((_, ink)) = palette.contrast_row(false, false) {
            let mut edit_bounds = draw.rcItem;
            edit_bounds.left += px(6);
            edit_bounds.right = line.start - px(6);
            shapes::focus_underline(draw.hDC, edit_bounds, ink, 2);
        }
    }

    pub(in super::super) fn draw(&self, draw: &DRAWITEMSTRUCT) -> bool {
        if draw.hwndItem == self.edit.frame {
            self.draw_frame(draw);
            return true;
        }
        if draw.hwndItem != self.toggle {
            return false;
        }

        let state = win32::ButtonState::with_hover(draw, self.toggle_hovered());
        let palette = active_palette();
        let (fill, ink, _) = state.icon_colors(&palette);
        let dc = draw.hDC;
        let rect = draw.rcItem;
        shapes::smooth_rounded(dc, rect, px(8), palette.input, fill, None);
        shapes::chevron(
            dc,
            rect,
            shapes::arrow_width(),
            self.results.visible(),
            fill,
            ink,
        );
        true
    }
}
