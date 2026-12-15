use super::{AppIcon, AppInfo, Source, win32};
use crate::config::normalize_target_note;
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
    FILE_ATTRIBUTE_RECALL_ON_OPEN, FILE_ATTRIBUTE_REPARSE_POINT, GetDriveTypeW, GetFileAttributesW,
    GetFileVersionInfoSizeW, GetFileVersionInfoW, INVALID_FILE_ATTRIBUTES, VerQueryValueW,
};
use windows::Win32::UI::{
    Shell::SHDefExtractIconW,
    WindowsAndMessaging::{CopyIcon, HICON},
};
use windows::core::{Owned, PCWSTR, w};

pub(super) fn read(mut source: Source, old: Option<&AppInfo>) -> Option<AppInfo> {
    if !local_file(&mut source.path) {
        return None;
    }
    let path = PCWSTR(source.path.as_ptr());
    let name = old
        .and_then(|app| app.name.clone())
        .or_else(|| version_name(path));
    let icon = match old
        .filter(|app| app.source.size == source.size)
        .and_then(AppInfo::icon)
    {
        Some(icon) => {
            name.as_ref()?;
            // 이전 행이 이 핸들을 계속 사용하므로 이름 복구에 성공한 경우에만 복사
            Some(AppIcon(unsafe { Owned::new(CopyIcon(icon).ok()?) }))
        }
        None => extract_icon(path, source.size),
    };
    Some(AppInfo { source, name, icon })
}

fn extract_icon(path: PCWSTR, size: i32) -> Option<AppIcon> {
    let mut icon = HICON::default();
    let result = unsafe { SHDefExtractIconW(path, 0, 0, Some(&mut icon), None, size as u32) };
    let icon = unsafe { Owned::new(icon) };
    (result.is_ok() && !icon.is_invalid()).then_some(AppIcon(icon))
}

pub(super) fn local_file(path: &mut [u16]) -> bool {
    const DRIVE_REMOVABLE: u32 = 2;
    const DRIVE_FIXED: u32 = 3;
    if path.len() < 5
        || path.last() != Some(&0)
        || !matches!(path[0], 65..=90 | 97..=122)
        || path[1..3] != [b':' as u16, b'\\' as u16]
        || path[3..path.len() - 1]
            .split(|&c| c == b'\\' as u16)
            .any(|part| {
                part.is_empty()
                    || matches!(part.last(), Some(32 | 46))
                    || part.iter().any(|&c| {
                        matches!(c, 0..=31 | 127..=159)
                            || (c < 128 && br#""*/:<>?|"#.contains(&(c as u8)))
                    })
            })
    {
        return false;
    }
    let root = [path[0], path[1], path[2], 0];
    if !matches!(
        unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) },
        DRIVE_REMOVABLE | DRIVE_FIXED
    ) {
        return false;
    }
    // 연결 지점이나 온라인 전용 파일을 통해 외부 경로를 열지 않음
    let skip = FILE_ATTRIBUTE_REPARSE_POINT
        | FILE_ATTRIBUTE_OFFLINE
        | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS
        | FILE_ATTRIBUTE_RECALL_ON_OPEN;
    for i in 3..path.len() {
        if path[i] == b'\\' as u16 || path[i] == 0 {
            let saved = std::mem::replace(&mut path[i], 0);
            let attrs = unsafe { GetFileAttributesW(PCWSTR(path.as_ptr())) };
            path[i] = saved;
            if attrs == INVALID_FILE_ATTRIBUTES
                || attrs & skip.0 != 0
                || (saved == 0 && attrs & FILE_ATTRIBUTE_DIRECTORY.0 != 0)
            {
                return false;
            }
        }
    }
    true
}

fn version_name(path: PCWSTR) -> Option<String> {
    let bytes = unsafe { GetFileVersionInfoSizeW(path, None) };
    if bytes == 0 || bytes > 1024 * 1024 {
        return None;
    }
    let mut block = vec![0u16; (bytes as usize).div_ceil(2)];
    unsafe { GetFileVersionInfoW(path, None, bytes, block.as_mut_ptr().cast()) }.ok()?;
    let translations = query(&block, w!("\\VarFileInfo\\Translation"), true).unwrap_or_default();
    let (translations, _) = translations.as_chunks::<2>();
    for field in ["FileDescription", "ProductName"] {
        for [language, codepage] in translations.iter().chain(&[[0x0409, 1200], [0x0409, 1252]]) {
            let locale = (u32::from(*language) << 16) | u32::from(*codepage);
            let key = format!(r"\StringFileInfo\{locale:08x}\{field}");
            if let Some(value) = win32::with_wide_text(&key, |key| query(&block, key, false))
                && let Some(name) = display_name(value)
            {
                return Some(name);
            }
        }
    }
    None
}

fn query(block: &[u16], key: PCWSTR, binary: bool) -> Option<&[u16]> {
    let mut ptr = std::ptr::null_mut();
    let mut len = 0;
    if !unsafe { VerQueryValueW(block.as_ptr().cast(), key, &mut ptr, &mut len) }.as_bool() {
        return None;
    }
    // Translation은 바이트 수, 문자열은 UTF-16 단위 수를 반환함
    let offset = ptr.addr().checked_sub(block.as_ptr().addr())?;
    if !offset.is_multiple_of(2) {
        return None;
    }
    let units = if binary { len / 2 } else { len };
    block.get(offset / 2..)?.get(..units as usize)
}

fn display_name(value: &[u16]) -> Option<String> {
    let mut name = String::from_utf16(value.split(|&c| c == 0).next()?).ok()?;
    name.retain(|ch| !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'));
    Some(normalize_target_note(&name)?.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wide::to_wide;

    #[test]
    fn description_is_a_single_bounded_line() {
        assert_eq!(
            display_name(&to_wide("  뮤직\r\n앱\u{202e}\0junk")).as_deref(),
            Some("뮤직 앱")
        );
        assert_eq!(display_name(&to_wide("\t ")), None);
        assert_eq!(display_name(&[0xd800]), None);
    }

    #[test]
    fn ignores_relative_and_network_paths() {
        for path in [
            r"player.exe",
            r"\\host\share\app.exe",
            r"\\?\UNC\host\share\app.exe",
            r"C:app.exe",
            r"C:\Games\..\app.exe",
            r"C:\Games\other.exe:app.exe",
            r"C:\Games/app.exe",
        ] {
            assert!(!local_file(&mut to_wide(path)));
        }
    }
}
