use super::geometry::{positive_rect_size, span_at_center};
use super::prelude::*;
use super::win32::{measure_selected_text, set_transparent_text, text_metrics, with_utf16};

const DRAW_TEXT_STACK_BUFFER_LEN: usize = 256;
pub(super) const SINGLE_LINE: DRAW_TEXT_FORMAT =
    DRAW_TEXT_FORMAT(DT_SINGLELINE.0 | DT_VCENTER.0 | DT_NOPREFIX.0);
pub(super) const ELLIPSIZED_LINE: DRAW_TEXT_FORMAT =
    DRAW_TEXT_FORMAT(SINGLE_LINE.0 | DT_END_ELLIPSIS.0);
pub(super) const CENTERED_TEXT: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(SINGLE_LINE.0 | DT_CENTER.0);

/// 어느 테마에서도 흐린 가장자리를 빼고 잴 수 있게 글자와 배경의 밝기 차이를 사용
pub(super) fn visible_ink(color: COLORREF, background: COLORREF) -> impl Fn(u32) -> bool {
    let luma = |p: u32| ((p >> 16) & 255) * 2126 + ((p >> 8) & 255) * 7152 + (p & 255) * 722;
    let bg = luma(background.0.swap_bytes() >> 8);
    let contrast = luma(color.0.swap_bytes() >> 8).abs_diff(bg);
    move |p| contrast != 0 && luma(p).abs_diff(bg) * 4 >= contrast
}

pub(super) fn ink_columns<'a>(
    pixels: &'a [u32],
    width: usize,
    visible: impl Fn(u32) -> bool + 'a,
) -> impl DoubleEndedIterator<Item = usize> + 'a {
    (0..width).filter(move |&x| pixels.chunks_exact(width).any(|row| visible(row[x])))
}

pub(super) fn text_ink_center_twice(
    pixels: &[u32],
    width: usize,
    columns: std::ops::Range<usize>,
    visible: impl Fn(u32) -> bool,
) -> Option<i32> {
    let rows = pixels.chunks_exact(width);
    let mut ink_rows = rows.enumerate().filter_map(|(y, row)| {
        row[columns.clone()]
            .iter()
            .any(|&p| visible(p))
            .then_some(y as i32)
    });
    let top = ink_rows.next()?;
    let bottom = ink_rows.next_back().unwrap_or(top);
    Some(top + bottom)
}

pub(super) fn draw_target_selection(hdc: HDC, row: RECT, color: COLORREF) {
    let mut selected = super::geometry::inset(row, px(2), px(3));
    // 테두리 펜이 없으면 GDI는 오른쪽과 아래쪽을 한 픽셀씩 덜 그림
    selected.right += 1;
    selected.bottom += 1;
    super::shapes::fill_rounded(hdc, selected, px(12), color);
}

/// DT_VCENTER의 기준은 글꼴의 줄 높이. 아이콘이 실제로 그려지는 위치와는 어긋날 수 있음
pub(super) fn draw_centered_icon(
    hdc: HDC,
    font: HGDIOBJ,
    glyph: &str,
    rect: RECT,
    color: COLORREF,
) {
    let Some(first) = glyph.chars().next() else {
        return;
    };
    let painter = TextPainter::new(hdc, font);
    let center_twice = rect.top + rect.bottom - 1;
    if !draw_selected_glyph(hdc, first, rect, center_twice, color) {
        painter.text(glyph, rect, color, CENTERED_TEXT, Some(center_twice));
    }
}

fn draw_selected_glyph(
    hdc: HDC,
    glyph: char,
    glyph_rect: RECT,
    target_center_twice: i32,
    color: COLORREF,
) -> bool {
    unsafe {
        let Some(metrics) = selected_glyph_metrics(hdc, glyph) else {
            return false;
        };
        let baseline = round_half_down(target_center_twice - glyph_center_from_baseline(metrics));
        let previous_alignment = SetTextAlign(hdc, TA_CENTER | TA_BASELINE);
        if previous_alignment == u32::MAX {
            return false;
        }
        set_transparent_text(hdc, color);
        let glyph_wide = [glyph as u16];
        let drawn = TextOutW(
            hdc,
            (glyph_rect.left + glyph_rect.right) / 2,
            baseline,
            &glyph_wide,
        )
        .as_bool();
        let _ = SetTextAlign(hdc, TEXT_ALIGN_OPTIONS(previous_alignment));
        drawn
    }
}

pub(super) fn selected_text_center(hdc: HDC, rect: RECT, reference: char) -> Option<i32> {
    let metrics = text_metrics(hdc)?;
    let extra_height = (rect.bottom - rect.top - metrics.tmHeight).max(0);
    let baseline = rect.top + extra_height / 2 + metrics.tmAscent;
    let glyph = selected_glyph_metrics(hdc, reference)?;
    Some(2 * baseline + glyph_center_from_baseline(glyph))
}

fn glyph_center_from_baseline(metrics: GLYPHMETRICS) -> i32 {
    metrics.gmBlackBoxY as i32 - 1 - 2 * metrics.gmptGlyphOrigin.y
}

pub(super) struct TextPainter {
    dc: HDC,
    _font: SelectedGdiObject,
}

impl TextPainter {
    pub(super) fn new(dc: HDC, font: HGDIOBJ) -> Self {
        Self {
            dc,
            _font: SelectedGdiObject::select(dc, font),
        }
    }

    pub(super) fn process_label(&self, label: &str, bounds: RECT, color: COLORREF) {
        with_utf16(label, None, &mut [0; DRAW_TEXT_STACK_BUFFER_LEN], |wide| {
            self.process_label_wide(wide, bounds, color);
        });
    }

    pub(super) fn process_label_wide(
        &self,
        mut label: &mut [u16],
        mut bounds: RECT,
        color: COLORREF,
    ) {
        // 같은 파일명의 프로세스를 구별할 수 있도록 긴 이름만 줄이고 PID는 끝까지 표시
        let prefix = b" (PID ".map(u16::from);
        let width = |text: &mut [u16]| measure_selected_text(self.dc, text, 0, SINGLE_LINE).1.right;
        if label.ends_with(&[b')' as u16])
            && let Some(split) = label.windows(prefix.len()).rposition(|part| part == prefix)
            && width(label) > bounds.right - bounds.left
        {
            let (name, suffix) = label.split_at_mut(split);
            let mut tag = bounds;
            tag.left = (tag.right - width(suffix)).max(tag.left);
            bounds.right = tag.left;
            self.wide(suffix, tag, color, SINGLE_LINE, None);
            label = name;
        }
        self.wide(label, bounds, color, ELLIPSIZED_LINE, None);
    }

    pub(super) fn text(
        &self,
        text: &str,
        rect: RECT,
        color: COLORREF,
        format: DRAW_TEXT_FORMAT,
        center: Option<i32>,
    ) {
        if !text.is_empty() {
            with_utf16(text, None, &mut [0; DRAW_TEXT_STACK_BUFFER_LEN], |wide| {
                self.wide(wide, rect, color, format, center);
            });
        }
    }

    pub(super) fn wide(
        &self,
        wide: &mut [u16],
        mut rect: RECT,
        color: COLORREF,
        format: DRAW_TEXT_FORMAT,
        target_center_twice: Option<i32>,
    ) {
        if wide.is_empty() {
            return;
        }
        let hdc = self.dc;
        set_transparent_text(hdc, color);
        if target_center_twice.is_some() && format.contains(DT_WORDBREAK) {
            let (width, available_height) = positive_rect_size(rect);
            let (_, measured) = measure_selected_text(hdc, wide, width, format);
            let (_, measured_height) = rect_size(measured);
            let block_height = measured_height.clamp(1, available_height);
            rect.top += (available_height - block_height).div_euclid(2);
            rect.bottom = rect.top.saturating_add(block_height);
        } else if let Some(target_center_twice) = target_center_twice
            && let Some(current_center_twice) = selected_text_center(hdc, rect, 'H')
        {
            let offset = round_half_down(target_center_twice - current_center_twice);
            rect.top = rect.top.saturating_add(offset);
            rect.bottom = rect.bottom.saturating_add(offset);
        }
        unsafe {
            let _ = DrawTextW(hdc, wide, &mut rect, format);
        }
    }
}

/// 반 픽셀까지 정수로 계산하려고 중심 좌표를 두 배로 표시. 정확히 중간이면 아래쪽 픽셀 선택
pub(super) fn centered_pixel_span(center_twice: i32, height: i32) -> (i32, i32) {
    let height = height.max(1);
    let top = round_half_down(center_twice - (height - 1));
    (top, top + height)
}

pub(super) fn centered_pixel_span_exact(center_twice: i32, preferred_height: i32) -> (i32, i32) {
    // 아래쪽 경계는 마지막 픽셀의 다음 행이므로 두 경계의 좌표 합에 맞춰 1을 더함
    let (top, height) = span_at_center(center_twice + 1, preferred_height);
    (top, top + height)
}

fn selected_glyph_metrics(hdc: HDC, glyph: char) -> Option<GLYPHMETRICS> {
    if glyph as u32 > u16::MAX as u32 {
        return None;
    }
    let identity = MAT2 {
        eM11: FIXED { fract: 0, value: 1 },
        eM12: FIXED::default(),
        eM21: FIXED::default(),
        eM22: FIXED { fract: 0, value: 1 },
    };
    let mut metrics = GLYPHMETRICS::default();
    let result = unsafe {
        GetGlyphOutlineW(
            hdc,
            glyph as u32,
            GGO_METRICS,
            &mut metrics,
            0,
            None,
            &identity,
        )
    };
    (result != u32::MAX && metrics.gmBlackBoxY > 0).then_some(metrics)
}

fn round_half_down(value_twice: i32) -> i32 {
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
    use super::{centered_pixel_span, centered_pixel_span_exact};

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
            draw_target_selection(bitmap.dc(), row, palette.selected_row);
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

    #[test]
    fn exact_pixel_span_returns_an_exclusive_bottom_edge() {
        assert_eq!(centered_pixel_span_exact(10, 4), (3, 8));
    }
}
