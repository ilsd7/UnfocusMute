mod line;
mod process;
use super::geometry::positive_rect_size;
use super::prelude::*;
use super::win32::{measure_selected_text, set_transparent_text, with_utf16};
use line::Anchor;
use std::ops::Range;

const DRAW_TEXT_STACK_BUFFER_LEN: usize = 256;
pub(super) const SINGLE_LINE: DRAW_TEXT_FORMAT =
    DRAW_TEXT_FORMAT(DT_SINGLELINE.0 | DT_VCENTER.0 | DT_NOPREFIX.0);
pub(super) const ELLIPSIZED_LINE: DRAW_TEXT_FORMAT =
    DRAW_TEXT_FORMAT(SINGLE_LINE.0 | DT_END_ELLIPSIS.0);
pub(super) const CENTERED_TEXT: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(SINGLE_LINE.0 | DT_CENTER.0);

fn luma(p: u32) -> u32 {
    ((p >> 16) & 255) * 2126 + ((p >> 8) & 255) * 7152 + (p & 255) * 722
}

/// 어느 테마에서도 흐린 가장자리를 빼고 잴 수 있게 글자와 배경의 밝기 차이를 사용
pub(super) fn visible_ink(color: COLORREF, background: COLORREF) -> impl Fn(u32) -> bool {
    let blank = dib_pixel(background);
    let bg = luma(blank);
    let contrast = luma(dib_pixel(color)).abs_diff(bg);
    move |p| p != blank && contrast != 0 && luma(p).abs_diff(bg) * 4 >= contrast
}

pub(super) fn ink_columns(
    pixels: &[u32],
    stride: usize,
    width: usize,
    visible: impl Fn(u32) -> bool,
) -> Option<(usize, usize)> {
    let mut columns =
        (0..width).filter(|&x| pixels.chunks_exact(stride).any(|row| visible(row[x])));
    let first = columns.next()?;
    Some((first, columns.next_back().unwrap_or(first)))
}

pub(super) fn text_ink_center_twice(
    pixels: &[u32],
    stride: usize,
    columns: Range<usize>,
    visible: impl Fn(u32) -> bool,
) -> Option<i32> {
    let (top, bottom) = ink_rows(pixels, stride, columns, visible)?;
    Some(top + bottom)
}

pub(super) fn ink_centroid_twice(
    pixels: &[u32],
    stride: usize,
    columns: Range<usize>,
    visible: impl Fn(u32) -> bool,
) -> Option<i32> {
    if columns.is_empty() {
        return None;
    }
    // 모음 부호나 꼬리 획에 쏠리지 않도록 각 줄의 글자 픽셀 수로 가중 평균
    let mut count = 0;
    let mut sum = 0;
    for (y, row) in pixels.chunks_exact(stride).enumerate() {
        let weight = row[columns.clone()].iter().filter(|&&p| visible(p)).count() as i64;
        count += weight;
        sum += weight * y as i64;
    }
    (count > 0).then(|| (2 * sum / count) as i32)
}

pub(super) fn ink_offset(center_twice: Option<i32>, target_twice: i32) -> i32 {
    center_twice.map_or(0, |y| (target_twice - y).div_euclid(2))
}

pub(super) fn ink_rows(
    pixels: &[u32],
    stride: usize,
    columns: Range<usize>,
    visible: impl Fn(u32) -> bool,
) -> Option<(i32, i32)> {
    let mut rows = pixels
        .chunks_exact(stride)
        .enumerate()
        .filter(|(_, row)| row[columns.clone()].iter().any(|&p| visible(p)));
    let (top, _) = rows.next()?;
    let bottom = rows.next_back().map_or(top, |(y, _)| y);
    Some((top as i32, bottom as i32))
}

pub(super) fn draw_target_selection(hdc: HDC, row: RECT, palette: &ThemePalette) {
    let selected = super::geometry::inset(row, px(2), px(3));
    super::shapes::smooth_rounded(
        hdc,
        selected,
        px(12),
        palette.panel,
        palette.selected_row,
        None,
    );
}

pub(super) struct TextPainter {
    dc: HDC,
    font: HGDIOBJ,
    _selection: SelectedGdiObject,
}

impl TextPainter {
    pub(super) fn new(dc: HDC, font: HGDIOBJ) -> Self {
        Self {
            dc,
            font,
            _selection: SelectedGdiObject::select(dc, font),
        }
    }

    pub(super) fn ink_span(
        &self,
        text: &str,
        rect: RECT,
        format: DRAW_TEXT_FORMAT,
    ) -> Option<Range<i32>> {
        let mut buf = [0; DRAW_TEXT_STACK_BUFFER_LEN];
        let ink = with_utf16(text, None, &mut buf, |s| {
            self.line_ink(s, rect, format, Anchor::Label)
        })?;
        Some(ink.left + ink.dx..ink.right + ink.dx)
    }

    /// 한 줄을 정렬하면 실제 글자가 차지한 좌우 범위를 반환
    pub(super) fn text(
        &self,
        text: &str,
        rect: RECT,
        color: COLORREF,
        format: DRAW_TEXT_FORMAT,
        center: Option<i32>,
    ) -> RECT {
        with_utf16(text, None, &mut [0; DRAW_TEXT_STACK_BUFFER_LEN], |wide| {
            self.wide(wide, rect, color, format, center)
        })
    }

    pub(super) fn wide(
        &self,
        wide: &mut [u16],
        rect: RECT,
        color: COLORREF,
        format: DRAW_TEXT_FORMAT,
        center: Option<i32>,
    ) -> RECT {
        self.wide_with_anchor(wide, rect, color, format, center, Anchor::Label)
    }

    fn wide_with_anchor(
        &self,
        wide: &mut [u16],
        mut rect: RECT,
        color: COLORREF,
        format: DRAW_TEXT_FORMAT,
        target_center_twice: Option<i32>,
        anchor: Anchor,
    ) -> RECT {
        if wide.is_empty() {
            return rect;
        }
        let mut bounds = rect;
        let mut overhang = false;
        if target_center_twice.is_some() && format.contains(DT_WORDBREAK) {
            let (width, available_height) = positive_rect_size(rect);
            let (_, measured) = measure_selected_text(self.dc, wide, width, format);
            let (_, measured_height) = rect_size(measured);
            let block_height = measured_height.clamp(1, available_height);
            rect.top += (available_height - block_height).div_euclid(2);
            rect.bottom = rect.top.saturating_add(block_height);
        } else if let Some(target_center_twice) = target_center_twice
            && let Some(ink) = self.line_ink(wide, rect, format, anchor)
        {
            rect.left += ink.dx;
            rect.right += ink.dx;
            let offset = ink.vertical_offset(rect, target_center_twice);
            bounds.left = rect.left + ink.left;
            bounds.right = rect.left + ink.right;
            rect.top = rect.top.saturating_add(offset);
            rect.bottom = rect.bottom.saturating_add(offset);
            overhang = ink.left < 0;
        }
        self.draw(wide, rect, color, format, overhang);
        bounds
    }
}

/// 중심 좌표는 반 픽셀 단위. 두 픽셀의 중간이면 오른쪽이나 아래쪽을 선택
pub(super) fn centered_pixel_span(center_twice: i32, extent: i32) -> (i32, i32) {
    let extent = extent.max(1);
    let start = round_to_pixel(center_twice - (extent - 1));
    (start, start + extent)
}

fn round_to_pixel(value_twice: i32) -> i32 {
    (value_twice + 1).div_euclid(2)
}

#[cfg(test)]
pub(super) fn test_draw(hwnd: HWND) -> (super::memory_bitmap::MemoryBitmap, DRAWITEMSTRUCT) {
    let rect = win32::client_rect(hwnd).unwrap();
    let bitmap = super::memory_bitmap::MemoryBitmap::for_test(rect.right, rect.bottom);
    let draw = DRAWITEMSTRUCT {
        CtlID: unsafe { GetDlgCtrlID(hwnd) } as u32,
        hwndItem: hwnd,
        hDC: bitmap.dc(),
        rcItem: rect,
        ..Default::default()
    };
    (bitmap, draw)
}

#[cfg(test)]
mod tests {
    use super::centered_pixel_span;

    #[test]
    fn target_row_selection_leaves_rounded_ends() {
        use super::{draw_target_selection, px};
        use crate::windows_app::ui::geometry::edges;
        use crate::windows_app::ui::memory_bitmap::MemoryBitmap;
        use crate::windows_app::ui::targets::{TARGET_NAMED_ROW_HEIGHT, TARGET_PLAIN_ROW_HEIGHT};
        use crate::windows_app::ui::{shapes, theme::ThemeSurface};

        let width = px(160);
        let bitmap = MemoryBitmap::for_test(width, px(TARGET_NAMED_ROW_HEIGHT));
        let theme = ThemeSurface::current();
        let palette = &theme.palette;
        let pixel = |x, y| bitmap.pixel_at(x, y);
        for height in [px(TARGET_PLAIN_ROW_HEIGHT), px(TARGET_NAMED_ROW_HEIGHT)] {
            let row = edges(0, 0, width, height);
            let middle = height / 2;
            shapes::fill(bitmap.dc(), &row, palette.panel);
            draw_target_selection(bitmap.dc(), row, palette);
            for x in [px(2), width - px(2) - 1] {
                assert_eq!(pixel(x, px(3)), palette.panel);
                assert_eq!(pixel(x, middle), palette.selected_row);
            }
            assert_eq!(pixel(0, middle), palette.panel);
            assert_eq!(pixel(width - 1, middle), palette.panel);
            assert_eq!(pixel(2 * px(3), middle), palette.selected_row);
            assert_eq!(pixel(width / 2, middle), palette.selected_row);
        }
    }

    #[test]
    fn centered_pixel_span_preserves_height_and_rounds_half_pixel_ties_down() {
        for center_twice in 108..=117 {
            for height in 6..=11 {
                let (top, bottom) = centered_pixel_span(center_twice, height);
                let center_difference = top + bottom - 1 - center_twice;

                assert_eq!(bottom - top, height);
                assert!(matches!(center_difference, 0 | 1));
            }
        }
    }
}
