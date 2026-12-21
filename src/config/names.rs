use super::MAX_TARGET_NOTE_CHARS;
use std::{borrow::Cow, rc::Rc};

fn normalized_name(name: &str) -> Option<Cow<'_, str>> {
    has_valid_filename_chars(name).then(|| lowercase_if_needed(name))
}

pub(crate) fn lowercase_if_needed(text: &str) -> Cow<'_, str> {
    let mut chars = text.char_indices();
    for (offset, ch) in chars.by_ref() {
        let lower = filename_lowercase(ch);
        if lower == ch {
            continue;
        }
        if text.is_ascii() {
            return Cow::Owned(text.to_ascii_lowercase());
        }
        // Windows에 다시 비교를 요청하지 않도록 앞부분과 첫 변환 결과를 재사용
        let mut name = String::with_capacity(text.len());
        name.push_str(&text[..offset]);
        name.push(lower);
        name.extend(chars.map(|(_, c)| filename_lowercase(c)));
        return Cow::Owned(name);
    }
    Cow::Borrowed(text)
}

pub(crate) fn needs_lowercase(text: &str) -> bool {
    text.chars().any(|ch| filename_lowercase(ch) != ch)
}

fn filename_lowercase(ch: char) -> char {
    if ch.is_ascii() {
        return ch.to_ascii_lowercase();
    }
    // 단어 끝의 Σ도 σ로 찾을 수 있도록 글자마다 변환하되 Windows가 구별하는 글자는 원래대로 보존
    let mut lower = ch.to_lowercase();
    let (Some(single), None) = (lower.next(), lower.next()) else {
        return ch;
    };
    #[cfg(windows)]
    if single != ch {
        use windows::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};
        let order = unsafe {
            CompareStringOrdinal(
                ch.encode_utf16(&mut [0; 2]),
                single.encode_utf16(&mut [0; 2]),
                true,
            )
        };
        if order != CSTR_EQUAL {
            return ch;
        }
    }
    single
}

fn file_name(input: &str) -> Option<&str> {
    if input.contains('\0') {
        return None;
    }
    let path = input
        .trim()
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(input);
    let name = path.rsplit(['\\', '/']).next()?;
    if name.contains('"') || name.ends_with(char::is_whitespace) {
        return Some(unquote_process_name(name));
    }
    Some(name)
}

pub(crate) fn normalize_manual_process_name(input: &str) -> Option<Cow<'_, str>> {
    normalized_name(unquote_process_name(input))
}

pub(crate) fn trim_input_padding_start(input: &str) -> &str {
    input.trim_start_matches(|ch| matches!(ch, '\t'..='\r' | ' '))
}

pub(crate) fn unquote_process_name(input: &str) -> &str {
    let input = input.trim_end();
    // 따옴표 안의 공백과 파일명 맨 앞의 전각 공백은 이름의 일부
    input
        .trim_start()
        .strip_prefix('"')
        .unwrap_or_else(|| trim_input_padding_start(input))
        .trim_matches('"')
        .trim_end()
}

pub(crate) fn normalize_process_name(input: &mut Rc<str>) -> Option<&str> {
    match normalized_name(file_name(input)?)? {
        Cow::Borrowed(name) if name.len() == input.len() => {}
        name => *input = name.as_ref().into(),
    }
    Some(input)
}

pub fn is_normalized_process_name(input: &str) -> bool {
    has_valid_filename_chars(input)
        && !input.ends_with(char::is_whitespace)
        && !needs_lowercase(input)
}

pub(crate) fn is_supported_target_process_name(input: &str) -> bool {
    is_normalized_process_name(input) && is_supported_normalized_target_process_name(input)
}

pub(crate) fn is_supported_normalized_target_process_name(input: &str) -> bool {
    let Some((stem, extension)) = input.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty()
        && !extension.is_empty()
        && !extension.contains(char::is_whitespace)
        && !windows_reserved_device_name(stem)
}

fn windows_reserved_device_name(name: &str) -> bool {
    let device_name = name.split('.').next().unwrap_or(name);
    let port = device_name
        .strip_prefix("com")
        .or_else(|| device_name.strip_prefix("lpt"));
    match port {
        Some(number) => {
            matches!(number.as_bytes(), [b'1'..=b'9']) || matches!(number, "¹" | "²" | "³")
        }
        None => matches!(
            device_name,
            "con" | "prn" | "aux" | "nul" | "conin$" | "conout$"
        ),
    }
}

fn note_chars(text: &str) -> impl Iterator<Item = char> + '_ {
    let mut was_space = true;
    text.chars()
        .filter_map(move |ch| {
            let space = ch.is_whitespace() || ch.is_control();
            if space && was_space {
                return None;
            }
            was_space = space;
            Some(if space { ' ' } else { ch })
        })
        .take(MAX_TARGET_NOTE_CHARS)
}

pub(super) fn is_normalized_note(text: &str) -> bool {
    !text.is_empty() && !text.ends_with(' ') && note_chars(text).eq(text.chars())
}

pub(crate) fn normalize_target_note(input: &str) -> Option<Cow<'_, str>> {
    if is_normalized_note(input) {
        return Some(Cow::Borrowed(input));
    }
    let mut note: String = note_chars(input).collect();
    if note.ends_with(' ') {
        note.pop();
    }
    (!note.is_empty()).then_some(Cow::Owned(note))
}

pub(crate) fn normalize_supported_process_name_utf16(input: &[u16]) -> Option<String> {
    let units = input.split(|&unit| unit == 0).next()?;
    let component = units.rsplit(|&unit| matches!(unit, 0x2f | 0x5c)).next()?;
    let mut name = String::from_utf16(component).ok()?;
    if !has_valid_filename_chars(&name) {
        return None;
    }
    // 한글 파일명에 붙은 .EXE처럼 ASCII만 바뀌면 UTF-8 버퍼를 그대로 사용
    name.make_ascii_lowercase();
    if !name.is_ascii()
        && let Cow::Owned(lower) = lowercase_if_needed(&name)
    {
        name = lower;
    }
    is_supported_normalized_target_process_name(&name).then_some(name)
}

fn has_valid_filename_chars(name: &str) -> bool {
    !name.is_empty()
        && !name.bytes().any(|byte| {
            byte < 0x20
                || matches!(
                    byte,
                    b'<' | b'>' | b':' | b'"' | b'/' | b'\\' | b'|' | b'?' | b'*'
                )
        })
}

#[cfg(test)]
mod tests;
