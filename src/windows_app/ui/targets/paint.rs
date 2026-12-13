use super::super::prelude::*;
use super::super::{AppWindow, drawing, memory_bitmap::paint_client, shapes};
use super::{drag, selection};

const HORIZONTAL_PADDING: i32 = 16;
const STATUS_GAP: i32 = 16;
const CENTER_LINE_HEIGHT: i32 = 22;
const NOTE_TOP: i32 = 5;
const NOTE_BOTTOM: i32 = 25;
const IDENTITY_TOP: i32 = 26;
const IDENTITY_BOTTOM_INSET: i32 = 4;

fn paint(app: &AppWindow, row: usize, rect: RECT, dc: HDC, painter: &drawing::TextPainter) {
    let Some((entry, target)) = app.target_list.preview(row) else {
        return;
    };
    let note = target.note.as_deref().unwrap_or_default();
    let palette = &app.theme.palette;
    let dragged = app.target_list.preview_selected_row();
    let selected = dragged.map_or_else(
        || selection::selected(app.target_list.hwnd, row),
        |to| row == to,
    );
    let contrast = palette.contrast_row(selected, false);
    let ink = |color| match contrast {
        Some((_, text)) => text,
        None if dragged == Some(row) => drag::preview_ink(color, palette.selected_row),
        None => color,
    };
    if let Some((background, _)) = contrast {
        shapes::fill(dc, &rect, background);
    } else if selected {
        drawing::draw_target_selection(dc, rect, palette.selected_row);
    }

    let padding = px(HORIZONTAL_PADDING);
    let left = rect.left + padding;
    let right = rect.right - padding;
    let status_left = right - px(app.target_list.status_width);
    let text_right = status_left - px(STATUS_GAP);
    let line_height = px(CENTER_LINE_HEIGHT);
    let center_top = rect.top + (rect.bottom - rect.top - line_height).max(0) / 2;
    let center_bottom = center_top + line_height;
    let draw_line = |text, bounds, color, alignment| {
        painter.text(
            text,
            bounds,
            ink(color),
            alignment | drawing::ELLIPSIZED_LINE,
            None,
        );
    };

    let label_bounds = |top, bottom| edges(left, top, text_right, bottom);
    let (identity_rect, enabled_ink) = if note.is_empty() {
        (label_bounds(center_top, center_bottom), palette.text)
    } else {
        let note_color = if target.enabled {
            palette.text
        } else {
            palette.disabled_text
        };
        draw_line(
            note,
            label_bounds(rect.top + px(NOTE_TOP), rect.top + px(NOTE_BOTTOM)),
            note_color,
            DT_LEFT | win32::rtl_text_format(entry.note_rtl),
        );
        (
            label_bounds(
                rect.top + px(IDENTITY_TOP),
                rect.bottom - px(IDENTITY_BOTTOM_INSET),
            ),
            palette.subtle_text,
        )
    };
    let identity_color = if target.enabled {
        enabled_ink
    } else {
        palette.status_paused
    };
    let muted = entry.muted;
    let status_color = match (muted, target.enabled) {
        (true, _) => palette.status_muted,
        (false, false) => palette.status_paused,
        (false, true) => palette.status_active,
    };
    painter.process_label(entry.label(target), identity_rect, ink(identity_color));
    draw_line(
        entry.status(target, app.strings),
        edges(status_left, center_top, right, center_bottom),
        status_color,
        DT_RIGHT,
    );
    if contrast.is_none() && row + 1 < app.target_list.rows.len() {
        let separator = edges(left, rect.bottom - px(1), right, rect.bottom);
        shapes::fill(dc, &separator, palette.border);
    }
}

impl AppWindow {
    pub(super) fn paint_target_list(&self, dc: HDC, top_row: usize, gap: i32) {
        let list = self.target_list.hwnd;
        paint_client(list, dc, |dc, client| {
            shapes::fill(dc, &client, self.theme.palette.panel);
            let painter = drawing::TextPainter::new(dc, self.fonts.list.handle());
            let first = top_row.saturating_sub(usize::from(gap > 0));
            for row in first..self.target_list.rows.len() {
                let Some(rect) = super::window::displayed_row_rect(list, row, gap)
                    .filter(|rect| rect.top < client.bottom)
                else {
                    break;
                };
                paint(self, row, rect, dc, &painter);
            }
        });
    }
}
