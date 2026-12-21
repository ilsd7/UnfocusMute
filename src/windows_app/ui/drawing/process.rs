use super::super::prelude::*;
use super::{
    Anchor, DRAW_TEXT_STACK_BUFFER_LEN, ELLIPSIZED_LINE, SINGLE_LINE, TextPainter,
    measure_selected_text, with_utf16,
};

fn pid_start(text: &[u16]) -> Option<usize> {
    let prefix = b" (PID ".map(u16::from);
    if !text.ends_with(&[b')' as u16]) {
        return None;
    }
    text.windows(prefix.len()).rposition(|part| part == prefix)
}

fn name_parts(text: &[u16]) -> (Anchor, Option<usize>) {
    let Some(last) = text.iter().rposition(|&c| c > 0xff) else {
        return (Anchor::LatinName, None);
    };
    let split = last + 1;
    let next = text.get(split).and_then(|&c| u8::try_from(c).ok());
    match (text[last], next) {
        // 받침 유무와 관계없이 뒤따르는 영문과 숫자의 높이를 일정하게 유지
        (0xac00..=0xd7a3, Some(c)) if c == b'.' || c.is_ascii_alphanumeric() => {
            (Anchor::Glyph('가' as u16), Some(split))
        }
        (0x0900..=0x097f, Some(b'.')) if !text[split + 1..].contains(&(b'.' as u16)) => {
            (Anchor::Glyph(super::line::DEVANAGARI_GLYPH), Some(split))
        }
        // 아랍어와 숫자처럼 표시 순서가 달라지는 조합은 Windows가 한 번에 배치
        _ => (Anchor::Label, None),
    }
}

impl TextPainter {
    fn width(&self, text: &mut [u16]) -> i32 {
        measure_selected_text(self.dc, text, 0, SINGLE_LINE).1.right
    }

    pub(in super::super) fn process_label(&self, label: &str, bounds: RECT, color: COLORREF) {
        let mut buf = [0; DRAW_TEXT_STACK_BUFFER_LEN];
        with_utf16(label, None, &mut buf, |mut text| {
            let mut rect = bounds;
            if let Some(split) = pid_start(text)
                && self.width(text) > rect.right - rect.left
            {
                let (name, suffix) = text.split_at_mut(split);
                let tag = self.reserve_suffix(&mut rect, suffix);
                self.wide(suffix, tag, color, SINGLE_LINE, None);
                text = name;
            }
            self.wide(text, rect, color, ELLIPSIZED_LINE, None);
        });
    }

    fn reserve_suffix(&self, bounds: &mut RECT, suffix: &mut [u16]) -> RECT {
        let mut tag = *bounds;
        tag.left = (tag.right - self.width(suffix)).max(tag.left);
        bounds.right = tag.left;
        tag
    }

    pub(in super::super) fn process_result(
        &self,
        mut text: &mut [u16],
        count_start: Option<usize>,
        mut rect: RECT,
        color: COLORREF,
    ) {
        let suffix = count_start.or_else(|| pid_start(text));
        let name_end = suffix.unwrap_or(text.len());
        let (anchor, latin_start) = name_parts(&text[..name_end]);
        let clipped = (suffix.is_some() || latin_start.is_some())
            && self.width(text) > rect.right - rect.left;

        // 같은 이름의 프로세스를 구별할 수 있도록 PID는 남기고 파일명만 줄임
        if let Some(start) = suffix
            && (!clipped || count_start.is_none())
        {
            let (name, tag) = text.split_at_mut(start);
            let area = if clipped {
                self.reserve_suffix(&mut rect, tag)
            } else {
                RECT {
                    left: rect.left + self.width(name),
                    ..rect
                }
            };
            self.result_suffix(tag, area, color);
            text = name;
        }
        if rect.left >= rect.right || text.is_empty() {
            return;
        }
        let center = Some(pixel_center_y_twice(rect));
        if let Some(start) = latin_start
            && !clipped
        {
            let (stem, tail) = text.split_at_mut(start);
            let area = RECT {
                left: rect.left + self.width(stem),
                ..rect
            };
            // 전체가 들어가는 행에서는 j처럼 경계 왼쪽으로 뻗은 획도 표시
            self.wide(tail, area, color, SINGLE_LINE | DT_NOCLIP, center);
            text = stem;
        }
        self.wide_with_anchor(text, rect, color, ELLIPSIZED_LINE, center, anchor);
    }

    fn result_suffix(&self, suffix: &mut [u16], mut rect: RECT, color: COLORREF) {
        // 괄호는 숫자보다 아래로 길게 뻗으므로 각각의 중심을 행 가운데에 맞춤
        let (space, tag) = suffix.split_at_mut(1);
        let (open, rest) = tag.split_at_mut(1);
        let (value, close) = rest.split_at_mut(rest.len() - 1);
        rect.left += self.width(space);
        let center = Some(pixel_center_y_twice(rect));
        for part in [open, value, close] {
            if rect.left >= rect.right {
                break;
            }
            let right = (rect.left + self.width(part)).min(rect.right);
            self.wide(part, RECT { right, ..rect }, color, SINGLE_LINE, center);
            rect.left = right;
        }
    }
}
