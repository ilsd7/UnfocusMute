use super::super::prelude::*;
#[cfg(test)]
use super::to_wide;
use super::{invalidate_control, send};
use windows::Win32::Globalization::{
    U_COMBINING_SPACING_MARK, U_ENCLOSING_MARK, U_LEFT_TO_RIGHT, U_NON_SPACING_MARK,
    U_RIGHT_TO_LEFT, U_RIGHT_TO_LEFT_ARABIC, UCharCategory, UCharDirection,
};

// Windows 10 1703에서도 쓸 수 있도록 icuuc에 링크. 호출하는 스레드는 먼저 COM을 초기화해야 함
#[link(name = "icuuc")]
unsafe extern "C" {
    fn u_charDirection(codepoint: i32) -> UCharDirection;
    fn u_charType(codepoint: i32) -> i8;
}

pub(in super::super) fn decode_lossy(units: &[u16]) -> impl Iterator<Item = char> {
    char::decode_utf16(units.iter().copied()).map(|ch| ch.unwrap_or(char::REPLACEMENT_CHARACTER))
}

pub(in super::super) fn rtl_text_format(rtl: bool) -> DRAW_TEXT_FORMAT {
    if rtl {
        DT_RTLREADING
    } else {
        DRAW_TEXT_FORMAT(0)
    }
}

pub(in super::super) fn text_reads_rtl(text: &str, default_rtl: bool) -> bool {
    for ch in text.chars() {
        if ch.is_ascii_alphabetic() {
            return false;
        }
        if ch.is_ascii() || ch.is_numeric() {
            continue;
        }
        let codepoint = ch as i32;
        let rtl = match unsafe { u_charDirection(codepoint) } {
            U_LEFT_TO_RIGHT => false,
            U_RIGHT_TO_LEFT | U_RIGHT_TO_LEFT_ARABIC => true,
            _ => continue,
        };
        // 쓰기 방향이 정해진 모음 기호도 있지만 메모 전체의 방향을 정할 때는 제외
        let category = UCharCategory(i32::from(unsafe { u_charType(codepoint) }));
        if !matches!(
            category,
            U_NON_SPACING_MARK | U_ENCLOSING_MARK | U_COMBINING_SPACING_MARK
        ) {
            return rtl;
        }
    }
    default_rtl
}

pub(in super::super) fn set_rtl_reading(hwnd: HWND, rtl: bool) {
    if win32::set_ex_style(hwnd, WS_EX_RTLREADING, rtl) {
        invalidate_control(hwnd);
    }
}

pub(in super::super) fn with_utf16<R>(
    text: &str,
    suffix: Option<u16>,
    stack: &mut [u16],
    use_text: impl FnOnce(&mut [u16]) -> R,
) -> R {
    let mut spill = Vec::new();
    use_text(encode_utf16(text, suffix, stack, &mut spill))
}

fn encode_utf16<'a>(
    text: &str,
    suffix: Option<u16>,
    stack: &'a mut [u16],
    spill: &'a mut Vec<u16>,
) -> &'a mut [u16] {
    let mut units = text.encode_utf16().chain(suffix);
    let len = write_prefix(stack, &mut units);
    let Some(next) = units.next() else {
        return &mut stack[..len];
    };
    spill.reserve(stack.len() + 1 + units.size_hint().0);
    spill.extend_from_slice(stack);
    spill.push(next);
    spill.extend(units);
    spill
}

fn write_prefix(destination: &mut [u16], units: impl Iterator<Item = u16>) -> usize {
    let mut written = 0;
    for (slot, unit) in destination.iter_mut().zip(units) {
        *slot = unit;
        written += 1;
    }
    written
}

pub(in super::super) fn with_wide_text<T>(text: &str, use_text: impl FnOnce(PCWSTR) -> T) -> T {
    with_utf16(text, Some(0), &mut [0; 256], |wide| {
        use_text(PCWSTR(wide.as_ptr()))
    })
}

pub(in super::super) fn set_text(hwnd: HWND, text: &str) {
    with_wide_text(text, |wide| unsafe {
        let _ = SetWindowTextW(hwnd, wide);
    });
}

pub(in super::super) fn window_text_len(hwnd: HWND) -> usize {
    unsafe { GetWindowTextLengthW(hwnd) }.max(0) as usize
}

pub(in super::super) fn with_window_text<R>(
    hwnd: HWND,
    use_text: impl FnOnce(&mut [u16]) -> R,
) -> R {
    with_native_text(
        |buffer| match buffer {
            Some(buffer) => unsafe { GetWindowTextW(hwnd, buffer) }.max(0) as usize,
            None => window_text_len(hwnd),
        },
        use_text,
    )
}

pub(in super::super) fn with_native_text<R>(
    read: impl Fn(Option<&mut [u16]>) -> usize,
    use_text: impl FnOnce(&mut [u16]) -> R,
) -> R {
    let mut stack = [0u16; 256];
    let copied = read(Some(&mut stack));
    if copied + 1 == stack.len() {
        let len = read(None);
        if len > copied {
            let mut heap = vec![0; len + 1];
            let copied = read(Some(&mut heap));
            return use_text(&mut heap[..copied]);
        }
    }
    use_text(&mut stack[..copied])
}

pub(in super::super) fn window_text_into(hwnd: HWND, text: &mut String) -> bool {
    with_window_text(hwnd, |units| update_text(text, units))
}

// 이전 입력과 같은 앞부분은 남겨 두고 바뀐 부분만 UTF-8로 변환
fn update_text(text: &mut String, units: &[u16]) -> bool {
    let mut input = decode_lossy(units).peekable();
    let shared = text
        .chars()
        .take_while(|c| input.next_if_eq(c).is_some())
        .map(char::len_utf8)
        .sum();
    if shared == text.len() && input.peek().is_none() {
        return false;
    }
    text.truncate(shared);
    text.extend(input);
    true
}

pub(in super::super) fn storage_bytes_hint(text: &str) -> usize {
    (text.encode_utf16().count() + 1) * size_of::<u16>()
}

pub(in super::super) fn window_text_eq(hwnd: HWND, expected: &str) -> bool {
    with_window_text(hwnd, |text| decode_lossy(text).eq(expected.chars()))
}

// x86의 NOTIFYICONDATAW처럼 정렬이 보장되지 않는 필드에도 값으로 대입
pub(in super::super) fn wide_fixed<const N: usize>(text: &str) -> [u16; N] {
    let mut units = [0; N];
    let len = write_prefix(&mut units[..N.saturating_sub(1)], text.encode_utf16());
    if let Some(last @ 0xd800..=0xdbff) = units[..len].last_mut() {
        *last = 0;
    }
    units
}

pub(in super::super) fn set_edit_caret_to_end(hwnd: HWND, text: &str) {
    let position = text.encode_utf16().count();
    unsafe {
        send(
            hwnd,
            windows::Win32::UI::Controls::EM_SETSEL,
            position,
            position as isize,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updating_text_reuses_the_buffer_and_respects_character_boundaries() {
        let mut text = String::with_capacity(32);
        let buffer = text.as_ptr();
        for (next, changed) in [
            ("game.exe", true),
            ("game.exe", false),
            ("chat.exe", true),
            ("한🎮", true),
            ("한🎮.exe", true),
            ("한", true),
            ("한", false),
            ("", true),
            ("", false),
        ] {
            assert_eq!(
                update_text(&mut text, &next.encode_utf16().collect::<Vec<_>>()),
                changed
            );
            assert_eq!(text, next);
            assert_eq!(text.as_ptr(), buffer);
        }
    }

    #[test]
    fn edit_text_round_trips_at_the_stack_buffer_boundary() {
        let (_parent, picker) = crate::windows_app::ui::search_picker::SearchPicker::message_only();
        let mut actual = String::new();
        for n in [254, 255, 256, 400, 0] {
            let text = "a".repeat(n);
            for expected in [format!("{text}🎧"), text] {
                set_text(picker.edit(), &expected);
                window_text_into(picker.edit(), &mut actual);
                assert_eq!(actual, expected);
            }
        }
    }

    #[test]
    fn text_buffers_encode_both_terminated_labels_and_measured_text() {
        for text in ["abc", "한글", "🎧", "abcd", ""] {
            let raw: Vec<_> = text.encode_utf16().collect();
            let terminated: Vec<_> = raw.iter().copied().chain([0]).collect();
            assert_eq!(to_wide(text), terminated);
            with_wide_text(text, |wide| assert_eq!(unsafe { wide.as_wide() }, raw));
            assert_eq!(storage_bytes_hint(text), 2 * terminated.len());
            for suffix in [None, Some(0), Some(u16::from(b' '))] {
                let mut expected = raw.clone();
                expected.extend(suffix);
                for capacity in [0, 3, 8] {
                    let mut stack = [0xffff; 8];
                    let ptr = stack.as_ptr();
                    with_utf16(text, suffix, &mut stack[..capacity], |wide| {
                        assert_eq!(wide, expected.as_slice());
                        assert_eq!(wide.as_ptr() == ptr, wide.len() <= capacity);
                    });
                }
            }
        }
    }

    #[test]
    fn append_decodes_ascii_unicode_and_unpaired_surrogates() {
        let mut output = String::from(">");
        output.extend(decode_lossy(&[97, 98, 99]));
        assert_eq!(output, ">abc");
        output.extend(decode_lossy(&[0xd55c, 0xae00, 0xd800]));
        assert_eq!(output, ">abc한글\u{fffd}");
    }

    #[test]
    fn fixed_buffer_stops_before_a_partial_character_and_terminates_the_result() {
        assert_eq!(wide_fixed::<0>("a"), [0u16; 0]);
        assert_eq!(wide_fixed("a"), [0]);
        assert_eq!(wide_fixed("a🎧"), [97, 0, 0]);
        assert_eq!(wide_fixed::<4>("a🎧"), to_wide("a🎧").as_slice());
        assert_eq!(wide_fixed("abcdef"), [97, 98, 99, 0]);
    }
}
