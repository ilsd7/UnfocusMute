use super::super::prelude::*;
use super::super::{
    AppWindow,
    drawing::{self, ELLIPSIZED_LINE, TextPainter, ink_centroid_twice, visible_ink},
    geometry::inset,
    main_layout::{TARGET_LIST_INSET, TARGET_TEXT_INSET},
    memory_bitmap::{MemoryBitmap, paint_client},
    shapes,
    theme::user_ui_scale,
};
use super::{apps::ICON_SIZE, selection};
use std::cell::Cell;

const COLUMN_GAP: i32 = 16;
const ICON_GAP: i32 = 12;
const LINE_SPACING: i32 = 18;

#[derive(Clone, Copy, Default, PartialEq)]
struct Layout {
    height: i32,
    status_start: i32,
    // 창을 드래그하는 동안 글꼴은 직전 배율을 유지
    ui_scale: i32,
    font_scale: i32,
}

impl Layout {
    fn new(app: &AppWindow, width: i32, height: i32) -> Self {
        Self {
            height,
            status_start: (width - px(app.target_list.status_width)).max(0),
            ui_scale: user_ui_scale(),
            font_scale: app.settled_ui_scale,
        }
    }

    fn columns(self, has_note: bool) -> (i32, i32) {
        let gap = px(COLUMN_GAP);
        let note_start = if has_note {
            let text_end = (self.status_start - gap).max(0);
            let usable = (text_end - gap).max(0);
            text_end - (usable * 2 / 5).min(px(180))
        } else {
            self.status_start
        };
        ((note_start - gap).max(0), note_start)
    }
}

// 앱 이름, 메모, 언어가 바뀌면 TargetRow도 교체됨
#[derive(Default)]
pub(super) struct RowAlignment(Cell<(Layout, [i32; 3])>);

impl RowAlignment {
    fn offsets(
        &self,
        dc: HDC,
        layout: Layout,
        note_start: i32,
        has_name: bool,
        draw: impl FnOnce(HDC),
    ) -> [i32; 3] {
        let (previous, offsets) = self.0.get();
        if previous == layout {
            return offsets;
        }
        let (width, height) = (layout.status_start, layout.height);
        let Some(mut mask) = MemoryBitmap::scratch(dc, width, height) else {
            return [0; 3];
        };
        let stride = mask.stride();
        let len = stride * height as usize;
        mask.pixels()[..len].fill(0);
        draw(mask.dc());
        let note = note_start as usize;
        let pixels = &mask.pixels()[..len];
        let visible = visible_ink(COLORREF(0xffffff), COLORREF(0));
        let center_twice = height - 1;
        let align = |rows: &[u32], columns, target_twice| {
            let y = ink_centroid_twice(rows, stride, columns, &visible);
            drawing::ink_offset(y, target_twice)
        };
        // 파일명 길이나 꼬리 획 때문에 제목이 밀리지 않도록 두 줄을 각각 정렬
        let (title, file) = if has_name {
            let half = height / 2;
            let spacing = px(LINE_SPACING).min(half);
            let (top, bottom) = pixels.split_at(half as usize * stride);
            (
                align(top, 0..note, center_twice - spacing),
                align(bottom, 0..note, center_twice + spacing - 2 * half),
            )
        } else {
            (0, align(pixels, 0..note, center_twice))
        };
        let note = align(pixels, note..width as usize, center_twice);
        let offsets = [title, file, note];
        mask.recycle();
        self.0.set((layout, offsets));
        offsets
    }
}

fn draw_app_icon(dc: HDC, rect: RECT, icon: Option<HICON>, background: COLORREF, ink: COLORREF) {
    let (width, height) = rect_size(rect);
    let size = width.min(height);
    let x = rect.left + (width - size) / 2;
    let (y, _) = drawing::centered_pixel_span(pixel_center_y_twice(rect), size);
    if let Some(icon) = icon
        && unsafe { DrawIconEx(dc, x, y, icon, size, size, 0, None, DI_NORMAL | DI_NOMIRROR) }
            .is_ok()
    {
        return;
    }
    let frame = inset(edges(x, y, x + size, y + size), px(3), px(4));
    shapes::smooth_rounded(dc, frame, px(6), background, background, Some(ink));
    let line = frame.top + px(5);
    shapes::fill(
        dc,
        &edges(frame.left, line, frame.right, line + px(1).max(1)),
        ink,
    );
}

fn paint(app: &AppWindow, row: usize, row_rect: RECT, dc: HDC) {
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
    let ink = |color| contrast.map_or(color, |(_, text)| text);
    // 다음 앱이 추가돼도 내용이 움직이지 않도록 마지막 행에도 구분선 자리 확보
    let mut rect = row_rect;
    if contrast.is_none() {
        rect.bottom -= px(1).max(1);
    }
    let background = if let Some((bg, _)) = contrast {
        shapes::fill(dc, &rect, bg);
        bg
    } else if selected {
        drawing::draw_target_selection(dc, rect, palette);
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
    let layout = Layout::new(app, width, rect_size(rect).1);
    let (label_end, note_start) = layout.columns(note.is_some());
    let name = entry.app_name();
    let identity = entry.label(target);
    let draw = |dc,
                origin: POINT,
                [title_dy, file_dy, note_dy]: [i32; 3],
                [title, detail]: [COLORREF; 2]| {
        let POINT { x, y } = origin;
        let column = |left, right, dy| edges(x + left, y + dy, x + right, y + dy + layout.height);
        let list_font = app.fonts.list.handle();
        let line = |rtl| ELLIPSIZED_LINE | win32::rtl_text_format(rtl);
        let mut file = column(0, label_end, file_dy);
        let font = if let Some(name) = name {
            let mut heading = column(0, label_end, title_dy);
            heading.bottom = heading.top + layout.height / 2;
            file.top += layout.height / 2;
            TextPainter::new(dc, app.fonts.app_name.handle()).text(
                name,
                heading,
                title,
                line(entry.app_rtl),
                None,
            );
            app.fonts.body.handle()
        } else {
            list_font
        };
        TextPainter::new(dc, font).process_label(identity, file, detail);
        if let Some(note) = note {
            let end = layout.status_start - px(COLUMN_GAP);
            let bounds = column(note_start, end, note_dy);
            TextPainter::new(dc, list_font).text(note, bounds, title, line(entry.note_rtl), None);
        }
    };
    let offsets = entry
        .alignment
        .offsets(dc, layout, note_start, name.is_some(), |dc| {
            draw(dc, POINT::default(), [0; 3], [COLORREF(0xffffff); 2]);
        });
    let labels = if dragged == Some(row) {
        [palette.subtle_text; 2]
    } else if !target.enabled {
        [palette.subtle_text, palette.status_paused]
    } else if name.is_some() {
        [palette.text, palette.subtle_text]
    } else {
        [palette.text; 2]
    };
    let state = match (entry.muted, target.enabled) {
        (true, _) => palette.status_muted,
        (false, false) => palette.status_paused,
        (false, true) => palette.subtle_text,
    };
    draw(dc, point(start, rect.top), offsets, labels.map(ink));
    TextPainter::new(dc, app.fonts.body.handle()).text(
        entry.status(target, app.strings),
        RECT {
            left: start + layout.status_start,
            ..content
        },
        ink(state),
        DT_RIGHT | ELLIPSIZED_LINE,
        Some(pixel_center_y_twice(content)),
    );
    if contrast.is_none() && row + 1 < app.target_list.rows.len() {
        shapes::divider(
            dc,
            point(content.left, row_rect.bottom),
            point(content.right, row_rect.bottom),
            palette.panel,
            palette.panel_border,
        );
    }
}

impl AppWindow {
    pub(super) fn paint_target_list(&self, dc: HDC, top_row: usize, gap: i32) {
        let list = self.target_list.hwnd;
        paint_client(list, dc, |dc, client| {
            shapes::fill(dc, &client, self.theme.palette.panel);
            let first = top_row.saturating_sub(usize::from(gap > 0));
            for row in first..self.target_list.rows.len() {
                let Some(rect) = super::window::displayed_row_rect(list, row, gap)
                    .filter(|rect| rect.top < client.bottom)
                else {
                    break;
                };
                if unsafe { RectVisible(dc, &rect).as_bool() } {
                    paint(self, row, rect, dc);
                }
            }
        });
    }
}

#[cfg(test)]
#[test]
fn target_columns_stay_aligned_when_status_changes() {
    use super::tests::TestList;
    use crate::i18n::Language;
    use drawing::text_ink_center_twice;

    let mut config = crate::fixtures::config(&["game.exe", "player.exe"]);
    config.set_target_note_at(0, "음악 재생 중에만 사용하는 긴 메모");
    let fixture = TestList::hidden(config, [540, 160]);
    let mut app = fixture.state.app.borrow_mut();
    app.target_list.status_width = 100;
    let palette = app.theme.palette;
    app.supply_app_names([0]);
    for lang in Language::ALL {
        app.config.language = lang;
        app.strings = lang.strings();
        app.rebuild_target_list();
        for row in 0..2 {
            let (width, height) = rect_size(fixture.rect(row));
            let rect = edges(0, 0, width, height);
            let padding = px(TARGET_TEXT_INSET) - px(TARGET_LIST_INSET);
            let start = padding + px(ICON_SIZE) + px(ICON_GAP);
            let layout = Layout::new(&app, width - padding - start, height);
            let (label_end, note_start) = layout.columns(row == 0);
            let status = start + layout.status_start;
            let note = start + note_start;
            let label_end = start + label_end;
            let mut bitmap = MemoryBitmap::for_test(width, height);
            let w = px(app.target_list.status_width);
            let content_height = height - px(1).max(1);
            let bounds = edges(0, 0, w, content_height);
            let mut button = MemoryBitmap::for_test(w, content_height);
            for (muted, label, color) in [
                (false, app.strings.target_ready(), palette.subtle_text),
                (true, app.strings.target_muted(), palette.status_muted),
            ] {
                app.target_list.rows[row].muted = muted;
                shapes::fill(bitmap.dc(), &rect, palette.panel);
                paint(&app, row, rect, bitmap.dc());
                let width = width as usize;
                let pixels = bitmap.pixels();
                let visible = visible_ink(palette.subtle_text, palette.panel);
                let measure = |a: i32, b: i32| {
                    text_ink_center_twice(pixels, width, a as usize..b as usize, &visible)
                };
                let centroid = |rows: &[u32], a: i32, b: i32| {
                    ink_centroid_twice(rows, width, a as usize..b as usize, &visible).unwrap()
                };
                let middle = content_height - 1;
                assert!(measure(label_end, note).is_none());
                assert!(measure(padding, start).unwrap().abs_diff(middle) <= 1);
                let center = if row == 0 {
                    assert!(measure(status - px(COLUMN_GAP), status).is_none());
                    assert!(centroid(pixels, note, status).abs_diff(middle) <= 2);
                    let half = content_height / 2;
                    let (title, file) = pixels.split_at(width * half as usize);
                    let top = centroid(title, start, label_end);
                    let bottom = 2 * half + centroid(file, start, label_end);
                    assert!((bottom - top).abs_diff(2 * px(LINE_SPACING)) <= 2);
                    (top + bottom) / 2
                } else {
                    centroid(pixels, start, label_end)
                };
                assert!(
                    center.abs_diff(middle) <= 2,
                    "{lang:?}, row={row}, muted={muted}"
                );
                shapes::fill(button.dc(), &bounds, palette.panel);
                TextPainter::new(button.dc(), app.fonts.body.handle()).text(
                    label,
                    bounds,
                    color,
                    drawing::CENTERED_TEXT,
                    Some(middle),
                );
                let w = w as usize;
                let expected = text_ink_center_twice(button.pixels(), w, 0..w, &visible).unwrap();
                assert_eq!(measure(status, width as i32 - padding), Some(expected));
            }
        }
    }
}
