use super::super::prelude::*;
use super::super::{
    AppWindow,
    drawing::{self, ELLIPSIZED_LINE, TextPainter, text_ink_center_twice, visible_ink},
    geometry::inset,
    main_layout::{TARGET_LIST_INSET, TARGET_TEXT_INSET},
    memory_bitmap::{MemoryBitmap, paint_client},
    shapes,
};
use super::{apps::ICON_SIZE, drag, selection};
use std::cell::Cell;

const COLUMN_GAP: i32 = 16;
const ICON_GAP: i32 = 12;
const LINE_HEIGHT: i32 = 20;

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    width: i32,
    height: i32,
    label_end: i32,
    note_start: i32,
    status_start: i32,
    font_scale: i32,
    muted: bool,
}

impl Layout {
    fn new(app: &AppWindow, width: i32, height: i32, has_note: bool, muted: bool) -> Self {
        let gap = px(COLUMN_GAP);
        let status_start = (width - px(app.target_list.status_width)).max(0);
        let text_end = (status_start - gap).max(0);
        let note_start = if has_note {
            let usable = (text_end - gap).max(0);
            text_end - (usable * 2 / 5).min(px(180))
        } else {
            status_start
        };
        Self {
            width,
            height,
            label_end: (note_start - gap).max(0),
            note_start,
            status_start,
            font_scale: app.settled_ui_scale,
            muted,
        }
    }
}

// 앱 이름, 메모, 언어가 바뀌면 TargetRow도 교체됨
#[derive(Default)]
pub(super) struct RowAlignment(Cell<Option<(Layout, [i32; 3])>>);

impl RowAlignment {
    fn offsets(
        &self,
        mask: &mut Option<MemoryBitmap>,
        dc: HDC,
        layout: Layout,
        draw: impl FnOnce(HDC),
    ) -> [i32; 3] {
        if let Some((previous, offsets)) = self.0.get()
            && previous == layout
        {
            return offsets;
        }
        let Layout { width, height, .. } = layout;
        let Some(mask) = MemoryBitmap::scratch(mask, dc, width, height) else {
            return [0; 3];
        };
        let len = width as usize * height as usize;
        mask.pixels()[..len].fill(0);
        draw(mask.dc());
        let note = layout.note_start as usize;
        let status = layout.status_start as usize;
        let width = width as usize;
        let pixels = &mask.pixels()[..len];
        let visible = visible_ink(COLORREF(0xffffff), COLORREF(0));
        let offsets = [0..note, note..status, status..width].map(|columns| {
            if columns.is_empty() {
                return 0;
            }
            text_ink_center_twice(pixels, width, columns, &visible)
                .map_or(0, |center| (height - 1 - center).div_euclid(2))
        });
        self.0.set(Some((layout, offsets)));
        offsets
    }
}

fn draw_app_icon(dc: HDC, rect: RECT, icon: Option<HICON>, background: COLORREF, ink: COLORREF) {
    let (width, height) = rect_size(rect);
    let size = width.min(height);
    let x = rect.left + (width - size) / 2;
    let y = rect.top + (height - size) / 2;
    if let Some(icon) = icon
        && unsafe { DrawIconEx(dc, x, y, icon, size, size, 0, None, DI_NORMAL | DI_NOMIRROR) }
            .is_ok()
    {
        return;
    }
    let frame = inset(edges(x, y, x + size, y + size), px(3), px(4));
    shapes::rounded(dc, frame, px(6), background, ink, PS_INSIDEFRAME);
    let line = frame.top + px(5);
    shapes::fill(
        dc,
        &edges(frame.left, line, frame.right, line + px(1).max(1)),
        ink,
    );
}

fn paint(app: &AppWindow, row: usize, rect: RECT, dc: HDC, mask: &mut Option<MemoryBitmap>) {
    let Some((entry, target)) = app.target_list.preview(row) else {
        return;
    };
    let note = target.note.as_deref();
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
    let background = if let Some((bg, _)) = contrast {
        shapes::fill(dc, &rect, bg);
        bg
    } else if selected {
        drawing::draw_target_selection(dc, rect, palette.selected_row);
        palette.selected_row
    } else {
        palette.panel
    };

    let content = inset(rect, px(TARGET_TEXT_INSET) - px(TARGET_LIST_INSET), 0);
    let icon = RECT {
        right: content.left + px(ICON_SIZE),
        ..content
    };
    let handle = entry.app.as_ref().and_then(|app| app.icon());
    draw_app_icon(dc, icon, handle, background, ink(palette.subtle_text));
    let start = icon.right + px(ICON_GAP);
    let width = (content.right - start).max(0);
    let layout = Layout::new(app, width, rect_size(rect).1, note.is_some(), entry.muted);
    let name = entry.app_name();
    let identity = entry.label(target);
    let status = entry.status(target, app.strings);
    let draw = |dc,
                origin: POINT,
                [label_dy, note_dy, status_dy]: [i32; 3],
                [title, detail, state]: [COLORREF; 3]| {
        let POINT { x, y } = origin;
        let column = |left, right, dy| edges(x + left, y + dy, x + right, y + dy + layout.height);
        let label = column(0, layout.label_end, label_dy);
        let body = TextPainter::new(dc, app.fonts.body.handle());
        let list_font = app.fonts.list.handle();
        let line = |rtl| ELLIPSIZED_LINE | win32::rtl_text_format(rtl);
        if let Some(name) = name {
            let center = label.top + layout.height / 2;
            let height = px(LINE_HEIGHT).min(layout.height / 2);
            let title_rect = edges(label.left, center - height, label.right, center);
            let file_rect = edges(label.left, center, label.right, center + height);
            TextPainter::new(dc, app.fonts.app_name.handle()).text(
                name,
                title_rect,
                title,
                line(entry.app_rtl),
                None,
            );
            body.process_label(identity, file_rect, detail);
        } else {
            TextPainter::new(dc, list_font).process_label(identity, label, detail);
        }
        if let Some(note) = note {
            let end = layout.status_start - px(COLUMN_GAP);
            let bounds = column(layout.note_start, end, note_dy);
            TextPainter::new(dc, list_font).text(note, bounds, title, line(entry.note_rtl), None);
        }
        let bounds = column(layout.status_start, layout.width, status_dy);
        body.text(status, bounds, state, DT_RIGHT | ELLIPSIZED_LINE, None);
    };
    let offsets = entry.alignment.offsets(mask, dc, layout, |dc| {
        draw(dc, POINT::default(), [0; 3], [COLORREF(0xffffff); 3]);
    });
    let (title, detail) = match (target.enabled, name) {
        (false, _) => (palette.disabled_text, palette.status_paused),
        (true, Some(_)) => (palette.text, palette.subtle_text),
        (true, None) => (palette.text, palette.text),
    };
    let state = match (entry.muted, target.enabled) {
        (true, _) => palette.status_muted,
        (false, false) => palette.status_paused,
        (false, true) => palette.subtle_text,
    };
    draw(
        dc,
        point(start, rect.top),
        offsets,
        [title, detail, state].map(ink),
    );
    if contrast.is_none() && row + 1 < app.target_list.rows.len() {
        let separator = RECT {
            top: rect.bottom - px(1).max(1),
            ..content
        };
        shapes::fill(dc, &separator, palette.panel_border);
    }
}

impl AppWindow {
    pub(super) fn paint_target_list(&self, dc: HDC, top_row: usize, gap: i32) {
        let list = self.target_list.hwnd;
        paint_client(list, dc, |dc, client| {
            shapes::fill(dc, &client, self.theme.palette.panel);
            let mut mask = None;
            let first = top_row.saturating_sub(usize::from(gap > 0));
            for row in first..self.target_list.rows.len() {
                let Some(rect) = super::window::displayed_row_rect(list, row, gap)
                    .filter(|rect| rect.top < client.bottom)
                else {
                    break;
                };
                if unsafe { RectVisible(dc, &rect).as_bool() } {
                    paint(self, row, rect, dc, &mut mask);
                }
            }
        });
    }
}

#[cfg(test)]
#[test]
fn icon_identity_note_and_status_share_the_same_visible_center() {
    use super::tests::TestList;
    use crate::i18n::Language;

    let mut config = crate::fixtures::config(&["game.exe", "player.exe"]);
    config.set_target_note_at(0, "음악 재생 중에만 사용하는 긴 메모");
    let fixture = TestList::hidden(config, [540, 160]);
    let mut app = fixture.state.app.borrow_mut();
    app.target_list.status_width = 100;
    let palette = app.theme.palette;
    app.target_list.apps.supply_game_info();
    let mut mask = None;
    for lang in Language::ALL {
        app.config.language = lang;
        app.strings = lang.strings();
        app.rebuild_target_list();
        for row in 0..2 {
            let (width, height) = rect_size(fixture.rect(row));
            let rect = edges(0, 0, width, height);
            let padding = px(TARGET_TEXT_INSET) - px(TARGET_LIST_INSET);
            let start = padding + px(ICON_SIZE) + px(ICON_GAP);
            let layout = Layout::new(&app, width - padding - start, height, row == 0, false);
            let status = start + layout.status_start;
            let note = start + layout.note_start;
            let label_end = start + layout.label_end;
            let mut bitmap = MemoryBitmap::for_test(width, height);
            for muted in [false, true] {
                app.target_list.rows[row].muted = muted;
                shapes::fill(bitmap.dc(), &rect, palette.panel);
                paint(&app, row, rect, bitmap.dc(), &mut mask);
                let width = width as usize;
                let pixels = bitmap.pixels();
                let visible = visible_ink(palette.subtle_text, palette.panel);
                let measure = |a: i32, b: i32| {
                    text_ink_center_twice(pixels, width, a as usize..b as usize, &visible)
                };
                assert!(measure(label_end, note).is_none());
                if row == 0 {
                    let label = start as usize..label_end as usize;
                    for line in pixels.chunks(width * (height as usize).div_ceil(2)) {
                        assert!(
                            text_ink_center_twice(line, width, label.clone(), &visible).is_some()
                        );
                    }
                    assert!(measure(status - px(COLUMN_GAP), status).is_none());
                }
                for (a, b) in [
                    (padding, start),
                    (start, label_end),
                    (note, status),
                    (status, width as i32 - padding),
                ] {
                    if a == b {
                        continue;
                    }
                    let center = measure(a, b).unwrap();
                    assert!(
                        (center - (height - 1)).abs() <= 2,
                        "{lang:?}, row={row}, muted={muted}"
                    );
                }
            }
        }
    }
}
