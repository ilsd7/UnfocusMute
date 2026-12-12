use super::{
    drawing::{SINGLE_LINE, TextPainter, text_ink_center_twice, visible_ink},
    geometry::edges,
    memory_bitmap::MemoryBitmap,
    theme::UiFont,
};
use std::cell::Cell;
use windows::Win32::Foundation::{COLORREF, RECT};
use windows::Win32::Graphics::Gdi::{
    DRAW_TEXT_FORMAT, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_NOCLIP, HDC, HGDIOBJ,
};

#[derive(Clone, Copy, PartialEq)]
struct Label {
    text: &'static str,
    width: i32,
    height: i32,
    format: DRAW_TEXT_FORMAT,
    color: COLORREF,
    background: COLORREF,
}

pub(super) struct HeaderFont {
    font: UiFont,
    ink: Cell<Option<(Label, Ink)>>,
}

impl HeaderFont {
    pub(super) fn new(font: UiFont) -> Self {
        Self {
            font,
            ink: Cell::default(),
        }
    }

    pub(super) fn handle(&self) -> HGDIOBJ {
        self.font.handle()
    }
}

#[derive(Clone, Copy)]
struct Ink {
    center_twice: i32,
    left: i32,
    right: i32,
}

pub(super) enum HeaderPart {
    Status { show_text: bool },
    SettingsLabel,
    SettingsIcon { center_twice: i32 },
}

pub(super) fn paint(
    dc: HDC,
    font: &HeaderFont,
    text: &'static str,
    mut rect: RECT,
    (background, color): (COLORREF, COLORREF),
    part: HeaderPart,
) -> (i32, RECT) {
    let row_center = rect.top + rect.bottom - 1;
    let (alignment, target, visible) = match part {
        HeaderPart::Status { show_text } => {
            (DT_LEFT | DT_END_ELLIPSIS | DT_NOCLIP, row_center, show_text)
        }
        HeaderPart::SettingsLabel => (DT_LEFT, row_center, true),
        HeaderPart::SettingsIcon { center_twice } => (DT_CENTER, center_twice, true),
    };
    let label = Label {
        text,
        width: rect.right - rect.left,
        height: rect.bottom - rect.top,
        format: alignment | SINGLE_LINE,
        color,
        background,
    };
    let ink = match font.ink.get() {
        Some((cached, ink)) if cached == label => ink,
        _ => {
            let ink = label.measure(dc, &font.font).unwrap_or(Ink {
                center_twice: label.height - 1,
                left: 0,
                right: label.width,
            });
            font.ink.set(Some((label, ink)));
            ink
        }
    };
    let focus_bounds = RECT {
        left: rect.left + ink.left,
        right: rect.left + ink.right,
        ..rect
    };
    let center = 2 * rect.top + ink.center_twice;
    let dy = (target - center).div_euclid(2);
    if visible {
        rect.top += dy;
        rect.bottom += dy;
        TextPainter::new(dc, font.handle()).text(text, rect, color, label.format, None);
    }
    // 반 픽셀 차이가 남을 수 있어 아이콘에는 글자가 실제로 그려진 중심을 전달
    (center + 2 * dy, focus_bounds)
}

impl Label {
    fn measure(self, dc: HDC, font: &UiFont) -> Option<Ink> {
        let mut mask = MemoryBitmap::new(dc, self.width, self.height)?;
        let bg = self.background.0.swap_bytes() >> 8;
        mask.pixels().fill(bg);
        let rect = edges(0, 0, self.width, self.height);
        // 첫 글자가 대문자면 아이콘을 그 글자의 세로 중심에 맞추고, 그 밖에는 문구 전체를 기준으로 삼음
        let reference = match self.text.chars().next() {
            Some(first) if first.is_uppercase() => &self.text[..first.len_utf8()],
            _ => self.text,
        };
        TextPainter::new(mask.dc(), font.handle()).text(
            reference,
            rect,
            self.color,
            self.format,
            None,
        );

        let width = self.width as usize;
        let pixels = mask.pixels();
        let visible = visible_ink(self.color, self.background);
        let center_twice = text_ink_center_twice(pixels, width, 0..width, &visible)?;
        let (left, right) = if self.format.contains(DT_CENTER) {
            let mut columns =
                (0..width).filter(|&x| pixels.chunks_exact(width).any(|row| visible(row[x])));
            let first = columns.next()?;
            (
                first as i32,
                columns.next_back().unwrap_or(first) as i32 + 1,
            )
        } else {
            (0, self.width)
        };
        Some(Ink {
            center_twice,
            left,
            right,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_app::ui::{theme::px, win32::SelectedGdiObject};
    use windows::Win32::{Foundation::SIZE, Graphics::Gdi::GetTextExtentPoint32W};

    #[test]
    fn icon_anchor_matches_the_painted_capital_or_uncased_label() {
        let font = HeaderFont::new(UiFont::new(10));
        let width = px(240);
        let height = px(28);
        let mut bitmap = MemoryBitmap::for_test(width, height + 1);
        let dc = bitmap.dc();
        let _font = SelectedGdiObject::select(dc, font.handle());
        let colors = (COLORREF(0), COLORREF(0xffffff));
        let visible = visible_ink(colors.1, colors.0);
        for (text, reference) in [
            ("Monitoring", "M"),
            ("Settings", "S"),
            ("État", "É"),
            ("모니터링 중", "모니터링 중"),
        ] {
            let mut size = SIZE::default();
            let reference: Vec<_> = reference.encode_utf16().collect();
            assert!(unsafe { GetTextExtentPoint32W(dc, &reference, &mut size) }.as_bool());
            let columns = 0..size.cx as usize;
            for h in [height, height + 1] {
                bitmap.pixels().fill(0);
                let rect = edges(0, 0, width, h);
                let (center, _) = paint(dc, &font, text, rect, colors, HeaderPart::SettingsLabel);
                let actual = text_ink_center_twice(
                    bitmap.pixels(),
                    width as usize,
                    columns.clone(),
                    &visible,
                );
                assert_eq!(actual, Some(center), "{text}, height {h}");
            }
        }
    }
}
