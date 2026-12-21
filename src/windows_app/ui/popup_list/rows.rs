use super::super::prelude::*;
use super::super::{
    drawing,
    geometry::inset,
    memory_bitmap::MemoryBitmap,
    process_choice::compact_group_label,
    shapes,
    theme::{ThemePalette, active_palette},
};
use super::MAX_POPUP_ROWS;
use std::cell::Cell;
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT_CTL_TYPE, ODS_COMBOBOXEDIT, ODS_DISABLED, ODS_SELECTED, ODT_COMBOBOX,
    ODT_LISTBOX,
};

const MIN_ROW_HEIGHT: i32 = 26;
pub(in super::super) const TEXT_INSET: i32 = 12;

pub(in super::super) fn row_height(hwnd: HWND, font: HGDIOBJ) -> i32 {
    (win32::font_line_metrics(hwnd, font).map_or(0, |line| line.height) + px(8))
        .max(px(MIN_ROW_HEIGHT))
}

fn is_picker(kind: DRAWITEMSTRUCT_CTL_TYPE, id: u32) -> bool {
    kind == ODT_COMBOBOX || (kind == ODT_LISTBOX && id != ID_TARGETS as u32)
}

pub(in super::super) unsafe fn owner_draw(message: u32, lp: LPARAM) -> Option<LRESULT> {
    match message {
        WM_MEASUREITEM => {
            let m = unsafe { (lp.0 as *mut MEASUREITEMSTRUCT).as_mut() }?;
            is_picker(m.CtlType, m.CtlID).then_some(())?;
            m.itemHeight = px(MIN_ROW_HEIGHT) as u32;
        }
        WM_DRAWITEM => {
            let d = unsafe { (lp.0 as *const DRAWITEMSTRUCT).as_ref() }?;
            is_picker(d.CtlType, d.CtlID).then_some(())?;
            super::super::memory_bitmap::paint_item(d, |item| {
                paint(item, &active_palette());
                Some(true)
            });
        }
        _ => return None,
    }
    Some(LRESULT(1))
}

fn paint(d: &DRAWITEMSTRUCT, palette: &ThemePalette) {
    let state = d.itemState.0;
    let selected = state & ODS_SELECTED.0 != 0 && state & ODS_COMBOBOXEDIT.0 == 0;
    let disabled = state & ODS_DISABLED.0 != 0;
    let contrast = palette.contrast_row(selected, disabled);
    let (background, ink) = contrast.unwrap_or((
        palette.panel,
        if disabled {
            palette.disabled_text
        } else {
            palette.text
        },
    ));
    if d.itemID == u32::MAX {
        shapes::fill(d.hDC, &d.rcItem, background);
        return;
    }
    let combo = d.CtlType == ODT_COMBOBOX;
    let index = d.itemID as usize;
    // 갱신 중에도 WM_DRAWITEM이 올 수 있어 현재 컨트롤의 문자열로 캐시를 확인
    let (text, count_start) = if combo {
        (NativeItems::Combo(d.hwndItem).label(index), None)
    } else {
        let mut text = NativeItems::List(d.hwndItem).label(index);
        let start = compact_group_label(&mut text, d.itemData);
        (text, start)
    };
    let mut row = Row {
        font: HGDIOBJ(unsafe { win32::send(d.hwndItem, WM_GETFONT, 0, 0) }.0 as _),
        count_start,
        text,
        size: rect_size(d.rcItem),
        margin: px(TEXT_INSET),
        background,
        ink,
    };
    // 선택을 옮길 때 이전 행을 바로 복원하도록 기본 배경의 검색 결과만 보관
    if !combo && !selected && contrast.is_none() && row.copy_cached(d).is_some() {
        return;
    }
    win32::with_saved_dc(d.hDC, || {
        shapes::fill(d.hDC, &d.rcItem, background);
        if selected && contrast.is_none() {
            shapes::menu_selection(d.hDC, d.rcItem, palette, px);
        }
        row.draw_text(d.hDC, d.rcItem, combo);
        if contrast.is_some() && win32::keyboard_focus(d) {
            unsafe {
                let _ = DrawFocusRect(d.hDC, &d.rcItem);
            }
        }
    });
}

#[derive(PartialEq)]
struct Row {
    font: HGDIOBJ,
    text: Vec<u16>,
    count_start: Option<usize>,
    size: (i32, i32),
    margin: i32,
    background: COLORREF,
    ink: COLORREF,
}

type CachedRow = Option<(Row, MemoryBitmap)>;

thread_local! {
    static RESULTS: Cell<Vec<CachedRow>> = const { Cell::new(Vec::new()) };
}

pub(in super::super) fn clear_rows() {
    RESULTS.set(Vec::new());
}

impl Row {
    fn draw_text(&mut self, dc: HDC, bounds: RECT, combo: bool) {
        let painter = TextPainter::new(dc, self.font);
        let rect = inset(bounds, self.margin, 0);
        if combo {
            let center = pixel_center_y_twice(rect);
            painter.wide(
                &mut self.text,
                rect,
                self.ink,
                drawing::ELLIPSIZED_LINE,
                Some(center),
            );
        } else {
            painter.process_result(&mut self.text, self.count_start, rect, self.ink);
        }
    }

    fn copy_cached(&mut self, d: &DRAWITEMSTRUCT) -> Option<()> {
        let mut rows = RESULTS.take();
        rows.resize_with(MAX_POPUP_ROWS, || None);
        let slot = &mut rows[d.itemID as usize % MAX_POPUP_ROWS];
        let (w, h) = self.size;
        let (bitmap, hit) = match slot.take() {
            Some((old, image)) if old.size == self.size => (image, old == *self),
            _ => (MemoryBitmap::new(d.hDC, w, h)?, false),
        };
        if !hit {
            let bounds = edges(0, 0, w, h);
            shapes::fill(bitmap.dc(), &bounds, self.background);
            self.draw_text(bitmap.dc(), bounds, false);
        }
        bitmap.copy_to(d.hDC, d.rcItem)?;
        let key = Self {
            text: std::mem::take(&mut self.text),
            ..*self
        };
        *slot = Some((key, bitmap));
        RESULTS.set(rows);
        Some(())
    }
}
