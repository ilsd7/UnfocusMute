mod runs;

use super::super::{
    drawing::{
        ELLIPSIZED_LINE, TextPainter, selected_text_center, text_ink_center_twice, visible_ink,
    },
    geometry::edges,
    memory_bitmap::MemoryBitmap,
    process_choice::compact_group_label,
    search_picker::MAX_POPUP_ROWS,
    win32::set_transparent_text,
};
use std::{cell::Cell, ops::Range};
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    DRAW_TEXT_FORMAT, DT_MODIFYSTRING, GdiTransparentBlt, HDC, HGDIOBJ,
};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;

// DT_MODIFYSTRING은 말줄임표를 버퍼에 직접 씀. 길이를 -1로 넘겨 뒤에 확보한 공간을 원문에서 제외
#[link(name = "user32")]
unsafe extern "system" {
    #[link_name = "DrawTextW"]
    fn draw_fitted(
        dc: HDC,
        text: *mut u16,
        len: i32,
        rect: *mut RECT,
        format: DRAW_TEXT_FORMAT,
    ) -> i32;
}

// 목록 내용이나 글꼴이 바뀌면 캐시를 비우므로 글자 자체는 키에 넣지 않음
#[derive(PartialEq)]
struct RowKey {
    row: u32,
    count: usize,
    size: (i32, i32),
    ink: COLORREF,
    background: COLORREF,
}

#[derive(Default)]
pub(in crate::windows_app::ui) struct RowImages(
    [Cell<Option<(RowKey, MemoryBitmap)>>; MAX_POPUP_ROWS],
);

pub(super) fn draw(
    d: &DRAWITEMSTRUCT,
    rect: RECT,
    (ink, background): (COLORREF, COLORREF),
    images: Option<&RowImages>,
    text: impl FnOnce() -> (HGDIOBJ, Vec<u16>),
) -> Option<()> {
    let (width, height) = super::super::geometry::rect_size(rect);
    let key = RowKey {
        row: d.itemID,
        count: d.itemData,
        size: (width, height),
        ink,
        background,
    };
    let blit = |bitmap: &MemoryBitmap| unsafe {
        GdiTransparentBlt(
            d.hDC,
            rect.left,
            rect.top,
            width,
            height,
            bitmap.dc(),
            0,
            0,
            width,
            height,
            background.0,
        )
        .as_bool()
    };
    let slot = images.map(|images| &images.0[d.itemID as usize % MAX_POPUP_ROWS]);
    let bitmap = match slot.and_then(Cell::take) {
        Some((old, bitmap)) if old == key && blit(&bitmap) => bitmap,
        _ => {
            let (font, label) = text();
            let bitmap = render(d.hDC, &key, font, label)?;
            blit(&bitmap).then_some(bitmap)?
        }
    };
    if let Some(slot) = slot {
        slot.set(Some((key, bitmap)));
    }
    Some(())
}

fn render(dest: HDC, key: &RowKey, font: HGDIOBJ, mut text: Vec<u16>) -> Option<MemoryBitmap> {
    let (width, height) = key.size;
    // 모음 부호가 글자 폭 밖으로 나올 수 있어 비트맵은 행 너비로 잡음
    let mut bitmap = MemoryBitmap::new(dest, width, height)?;
    let bg = key.background.0.swap_bytes() >> 8;
    bitmap.pixels().fill(bg);
    let dc = bitmap.dc();
    let painter = TextPainter::new(dc, font);
    let name_len = compact_group_label(&mut text, key.count).filter(|&len| len != 0);
    let original_len = text.len();
    let latin_filename = runs::is_latin(text.get(..name_len.unwrap_or(original_len))?);
    let mut bounds = edges(0, 0, width, height);
    if name_len.is_some() {
        set_transparent_text(dc, key.ink);
        text.resize(original_len + 5, 0);
        unsafe {
            draw_fitted(
                dc,
                text.as_mut_ptr(),
                -1,
                &mut bounds,
                ELLIPSIZED_LINE | DT_MODIFYSTRING,
            );
        }
        text.truncate(text.iter().position(|&c| c == 0)?);
    } else {
        painter.process_label_wide(&mut text, bounds, key.ink);
    }
    let columns = runs::columns(dc, &text, original_len, name_len, width)?;
    let pixels = bitmap.pixels();
    // 괄호는 기준선 아래까지 내려오므로 라틴 문자 파일명은 숫자에 맞춰 정렬
    let filename_center = if latin_filename {
        selected_text_center(dc, bounds, '0')
    } else {
        None
    };
    let visible = visible_ink(key.ink, key.background);
    for (cols, is_filename) in columns {
        let center = filename_center
            .filter(|_| is_filename)
            .or_else(|| text_ink_center_twice(pixels, width as usize, cols.clone(), &visible));
        if let Some(dy) = center
            .map(|c| (height - 1 - c).div_euclid(2))
            .filter(|&dy| dy != 0)
        {
            shift_columns(pixels, width as usize, cols, dy, bg);
        }
    }
    Some(bitmap)
}

fn shift_columns(pixels: &mut [u32], width: usize, cols: Range<usize>, dy: i32, bg: u32) {
    let height = pixels.len() / width;
    let band = |step: usize| {
        let y = if dy > 0 { height - 1 - step } else { step };
        let start = y * width + cols.start;
        start..start + cols.len()
    };
    // 악센트가 잘리지 않도록 빈 줄 범위 안에서만 이동
    let amount = (0..height.min(dy.unsigned_abs() as usize))
        .take_while(|&step| pixels[band(step)].iter().all(|&p| p & 0xffffff == bg))
        .count();
    if amount == 0 {
        return;
    }
    for step in 0..height - amount {
        pixels.copy_within(band(step + amount), band(step).start);
    }
    for step in height - amount..height {
        pixels[band(step)].fill(bg);
    }
}

#[cfg(test)]
mod tests;
