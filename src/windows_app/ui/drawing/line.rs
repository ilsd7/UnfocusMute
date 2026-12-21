use super::super::{memory_bitmap::MemoryBitmap, prelude::*};
use super::{
    TextPainter, ink_centroid_twice, ink_columns, ink_rows, luma, round_to_pixel,
    set_transparent_text, text_ink_center_twice, visible_ink,
};
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub(super) struct LineInk {
    center_twice: i32,
    pub(super) dx: i32,
    pub(super) left: i32,
    pub(super) right: i32,
    top: i32,
    bottom: i32,
}

impl LineInk {
    pub(super) fn vertical_offset(self, rect: RECT, target: i32) -> i32 {
        // 입력란처럼 높이가 빠듯할 때는 위아래 부호까지 보이는 범위 안에서만 이동
        let dy = round_to_pixel(target - (2 * rect.top + self.center_twice));
        dy.clamp(-self.top, rect.bottom - rect.top - 1 - self.bottom)
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Anchor {
    Label,
    LatinName,
    Glyph(u16),
}

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    font: HGDIOBJ,
    width: i32,
    height: i32,
    format: DRAW_TEXT_FORMAT,
    anchor: Anchor,
}

struct Measurement {
    layout: Layout,
    text: Box<[u16]>,
    ink: LineInk,
}

thread_local! {
    static LABELS: RefCell<Vec<Measurement>> = const { RefCell::new(Vec::new()) };
}

impl TextPainter {
    pub(in super::super) fn forget_font(font: HGDIOBJ) {
        let _ = LABELS.try_with(|labels| labels.borrow_mut().retain(|m| m.layout.font != font));
    }

    pub(super) fn line_ink(
        &self,
        text: &mut [u16],
        rect: RECT,
        format: DRAW_TEXT_FORMAT,
        anchor: Anchor,
    ) -> Option<LineInk> {
        const MAX_LABELS: usize = 32;
        let (width, height) = rect_size(rect);
        let layout = Layout {
            font: self.font,
            width,
            height,
            format,
            anchor,
        };
        if let Some(ink) = LABELS.with_borrow(|labels| {
            labels
                .iter()
                .rev()
                .find(|m| m.layout == layout && m.text.as_ref() == text)
                .map(|m| m.ink)
        }) {
            return Some(ink);
        }
        let ink = layout.measure(self.dc, text)?;
        LABELS.with_borrow_mut(|labels| {
            if labels.len() == MAX_LABELS {
                labels.remove(0);
            }
            labels.push(Measurement {
                layout,
                text: text.into(),
                ink,
            });
        });
        Some(ink)
    }

    pub(super) fn draw(
        &self,
        text: &mut [u16],
        mut rect: RECT,
        color: COLORREF,
        format: DRAW_TEXT_FORMAT,
        overhang: bool,
    ) {
        set_transparent_text(self.dc, color);
        if !overhang {
            let _ = unsafe { DrawTextW(self.dc, text, &mut rect, format) };
            return;
        }
        // 힌디어처럼 첫 글자가 시작점 왼쪽으로 뻗으면 컨트롤 안쪽 여백까지 그릴 수 있게 함
        if rect.left == 0 {
            rect.right += 1;
        } else {
            rect.left -= 1;
        }
        let mut params = DRAWTEXTPARAMS {
            cbSize: size_of::<DRAWTEXTPARAMS>() as u32,
            iLeftMargin: 1,
            ..Default::default()
        };
        unsafe {
            let _ = DrawTextExW(self.dc, text, &mut rect, format, Some(&raw mut params));
        }
    }
}

pub(super) const DEVANAGARI_GLYPH: u16 = 'ई' as u16;

fn reference_glyph(text: &[u16]) -> Option<u16> {
    if text.len() == 1 {
        return None;
    }
    // Windows, GitHub 등으로 시작하는 번역도 있어 라틴 문자와 공통 문장 부호는 건너뜀
    let script = text
        .iter()
        .copied()
        .find(|&c| c > 0xff && !(0x2000..=0x206f).contains(&c));
    match script {
        None => Some('H' as u16),
        Some(0x0900..=0x097f) => Some(DEVANAGARI_GLYPH),
        Some(0x0600..=0x06ff) => Some('ل' as u16),
        _ => None,
    }
}

impl Layout {
    // 대체 글꼴까지 반영하되 테마나 호버 색상에 따라 위치가 달라지지 않도록 흑백으로 측정
    fn measure(self, dc: HDC, text: &mut [u16]) -> Option<LineInk> {
        if self.width <= 0 {
            return None;
        }
        let mut mask = MemoryBitmap::scratch(dc, self.width + 1, self.height)?;
        let stride = mask.stride();
        let len = stride * self.height as usize;
        mask.pixels()[..len].fill(0);
        let white = COLORREF(0xffffff);
        let rect = edges(1, 0, self.width + 1, self.height);
        let painter = TextPainter::new(mask.dc(), self.font);
        painter.draw(text, rect, white, self.format, true);

        let pixels = &mut mask.pixels()[..len];
        let width = rect.right as usize;
        let visible = visible_ink(white, COLORREF(0));
        let (top, bottom) = ink_rows(pixels, stride, 0..width, &visible)?;
        let rows = &pixels[top as usize * stride..(bottom as usize + 1) * stride];
        let (first, last) = ink_columns(rows, stride, width, &visible)?;
        // 마스크 왼쪽의 1px 여백을 빼고 오른쪽 끝은 열린 구간으로 환산
        let (left, right) = (first as i32 - 1, last as i32);
        let dx = if self.format.contains(DT_CENTER) {
            let shift = self.width - left - right;
            // 반 픽셀에 걸리면 더 진한 쪽 획이 중앙에 가까워지도록 반올림
            let peak = |x: usize| rows.chunks_exact(stride).map(|row| luma(row[x])).max();
            let round_up = shift % 2 != 0 && peak(first) > peak(last);
            (shift + i32::from(round_up)).div_euclid(2)
        } else {
            0
        };
        let middle = top + bottom;
        let glyph_center = |mask: &mut MemoryBitmap, glyph: u16| {
            let end = width.min(self.height as usize + 1);
            for row in mask.pixels()[..len].chunks_exact_mut(stride) {
                row[..end].fill(0);
            }
            painter.draw(&mut [glyph], rect, white, super::SINGLE_LINE, true);
            text_ink_center_twice(&mask.pixels()[..len], stride, 0..end, &visible).unwrap_or(middle)
        };
        let center_twice = match self.anchor {
            Anchor::Label => reference_glyph(text).map_or(middle, |g| glyph_center(&mut mask, g)),
            Anchor::Glyph(glyph) => glyph_center(&mut mask, glyph),
            Anchor::LatinName => {
                let weight = ink_centroid_twice(rows, stride, first..last + 1, &visible)
                    .map_or(middle, |y| y + 2 * top);
                let digit = glyph_center(&mut mask, b'0' as u16);
                let body = round_to_pixel(digit + glyph_center(&mut mask, b'x' as u16));
                // g나 y의 꼬리 때문에 본문이 과하게 올라가지 않도록 획의 무게중심으로 제한
                middle.clamp(digit.min(body), weight.max(body))
            }
        };
        drop(painter);
        mask.recycle();
        Some(LineInk {
            top,
            bottom,
            center_twice,
            dx,
            left,
            right,
        })
    }
}

#[cfg(test)]
#[test]
fn localized_labels_stay_centered_across_font_sizes() {
    use super::super::{
        drawing::{CENTERED_TEXT, SINGLE_LINE},
        theme,
    };
    use crate::i18n::Language;

    let white = COLORREF(0xffffff);
    let visible = visible_ink(white, COLORREF(0));
    let original = theme::user_ui_scale();
    for scale in [1000, 1089, 1208, 3000] {
        theme::set_user_ui_scale(scale);
        let font = UiFont::new(theme::UI_FONT_POINTS);
        let (width, height) = (px(400), px(35));
        let mut bitmap = MemoryBitmap::for_test(width, height);
        let painter = TextPainter::new(bitmap.dc(), font.handle());
        for language in Language::ALL {
            let strings = language.strings();
            let reference = match language {
                Language::Hi => Some("ई"),
                Language::Ar => Some("ل"),
                Language::En | Language::Es | Language::Fr | Language::Pt => Some("H"),
                _ => None,
            };
            for (label, format) in [
                (strings.status_running(), SINGLE_LINE),
                (strings.add_selected(), CENTERED_TEXT),
                (strings.dialog_copy(), CENTERED_TEXT),
                (strings.target_note_cancel(), CENTERED_TEXT),
                (strings.process_search_placeholder(), SINGLE_LINE),
            ] {
                for top in [0, 1] {
                    let rect = edges(0, top, width, height);
                    let target = top + height - 1;
                    let mut center = |text, anchor| {
                        bitmap.pixels().fill(0);
                        painter.text(text, rect, white, format, anchor);
                        text_ink_center_twice(
                            bitmap.pixels(),
                            width as usize,
                            0..width as usize,
                            &visible,
                        )
                        .unwrap()
                    };
                    let shift = reference.map_or(0, |s| center(s, None) - center(label, None));
                    let body = center(label, Some(target)) + shift;
                    assert!(body.abs_diff(target) <= 1, "{label}, {scale}, {top}");
                    if format == CENTERED_TEXT {
                        let width = width as usize;
                        let (first, last) =
                            ink_columns(bitmap.pixels(), width, width, &visible).unwrap();
                        assert!((first + last + 1).abs_diff(width) <= 1, "{label}, {scale}");
                    }
                }
            }
        }
    }
    theme::set_user_ui_scale(original);
}

#[cfg(test)]
#[test]
fn hindi_overhang_and_marks_survive_alignment_at_control_edges() {
    use super::SINGLE_LINE;

    let font = UiFont::new(super::super::theme::UI_FONT_POINTS);
    let (width, height) = (px(200), px(24));
    let mut bitmap = MemoryBitmap::for_test(width, height);
    let painter = TextPainter::new(bitmap.dc(), font.handle());
    let white = COLORREF(0xffffff);
    let visible = visible_ink(white, COLORREF(0));
    let mut ink_count = |left, format, center| {
        bitmap.pixels().fill(0);
        let rect = edges(left, 0, width, height);
        painter.text("ट्रे में शुरू करें", rect, white, format, center);
        bitmap.pixels().iter().filter(|&&p| visible(p)).count()
    };
    let full = ink_count(px(4), SINGLE_LINE | DT_NOCLIP, None);
    assert!(full > 0);
    for center in [0, 2 * (height - 1)] {
        assert_eq!(ink_count(0, SINGLE_LINE, Some(center)), full);
    }
}
