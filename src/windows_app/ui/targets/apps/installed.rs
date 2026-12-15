use super::{Request, Source, resources, win32};
use crate::config::lowercase_if_needed;
use std::sync::Arc;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CLASSES_ROOT, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE,
    RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6432KEY, RegEnumValueW, RegGetValueW,
    RegOpenKeyExW,
};
use windows::core::{Owned, PWSTR, w};

enum Candidate {
    Missing,
    Unique(Vec<u16>),
    Ambiguous,
}

impl Candidate {
    fn apply(self, group: &mut [&mut Request], size: i32) {
        if let Self::Unique(path) = self {
            let app = resources::read(Source { path, size }, None).map(Arc::new);
            for request in group {
                request.app.clone_from(&app);
            }
        }
    }

    fn consider(&mut self, path: &str, exists: impl FnOnce(&mut [u16]) -> bool) {
        if matches!(self, Self::Ambiguous) {
            return;
        }
        if let Self::Unique(old) = self
            && String::from_utf16_lossy(&old[..old.len() - 1]).eq_ignore_ascii_case(path)
        {
            return;
        }
        let mut wide = win32::to_wide(path);
        if exists(&mut wide) {
            *self = if matches!(self, Self::Missing) {
                Self::Unique(wide)
            } else {
                Self::Ambiguous
            };
        }
    }
}

pub(super) fn find(stopped: &mut [&mut Request], size: i32) {
    if stopped.is_empty() {
        return;
    }
    let mut buffer = vec![0u16; 32_768];
    let mut missing = Vec::new();
    for group in stopped.chunk_by_mut(|a, b| a.name == b.name) {
        match registered_path(&group[0].name, &mut buffer) {
            Candidate::Missing => missing.push((group, Candidate::Missing)),
            candidate => candidate.apply(group, size),
        }
    }
    if missing.is_empty() {
        return;
    }
    // Windows 표시 이름은 등록 경로가 없는 파일에만 사용
    visit_display_paths(&mut buffer, |path| {
        let name = file_name(path);
        if let Ok(i) = missing.binary_search_by(|(g, _)| g[0].name.as_ref().cmp(&name)) {
            missing[i].1.consider(path, resources::local_file);
        }
    });
    for (group, candidate) in missing {
        candidate.apply(group, size);
    }
}

fn file_name(path: &str) -> std::borrow::Cow<'_, str> {
    lowercase_if_needed(path.rsplit('\\').next().unwrap_or_default())
}

fn registered_path(name: &str, buffer: &mut [u16]) -> Candidate {
    let mut candidate = Candidate::Missing;
    let app_paths = format!(r"Software\Microsoft\Windows\CurrentVersion\App Paths\{name}");
    let icon = format!(r"Applications\{name}\DefaultIcon");
    let open = format!(r"Applications\{name}\shell\open\command");
    for (root, key, wow32, command) in [
        (HKEY_CURRENT_USER, &app_paths, false, false),
        (HKEY_LOCAL_MACHINE, &app_paths, false, false),
        (HKEY_LOCAL_MACHINE, &app_paths, true, false),
        (HKEY_CLASSES_ROOT, &icon, false, false),
        (HKEY_CLASSES_ROOT, &open, false, true),
    ] {
        if let Some(value) = default_value(root, key, wow32, buffer)
            && let Some(path) = executable(&value, command)
            && file_name(path) == name
        {
            candidate.consider(path, resources::local_file);
            if matches!(candidate, Candidate::Ambiguous) {
                break;
            }
        }
    }
    candidate
}

fn default_value(root: HKEY, key: &str, wow32: bool, buffer: &mut [u16]) -> Option<String> {
    let mut bytes = size_of_val(buffer) as u32;
    let mut flags = RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
    if wow32 {
        flags |= RRF_SUBKEY_WOW6432KEY;
    }
    let data = Some(buffer.as_mut_ptr().cast());
    let status = win32::with_wide_text(key, |key| unsafe {
        RegGetValueW(root, key, None, flags, None, data, Some(&mut bytes))
    });
    if status != ERROR_SUCCESS {
        return None;
    }
    let value = buffer.get(..bytes as usize / 2)?;
    String::from_utf16(value.strip_suffix(&[0]).unwrap_or(value)).ok()
}

fn executable(value: &str, command: bool) -> Option<&str> {
    let value = value.trim();
    if let Some(quoted) = value.strip_prefix('"') {
        return Some(quoted.split_once('"')?.0);
    }
    if command {
        return value.split_whitespace().next();
    }
    if let Some((path, index)) = value.rsplit_once(',')
        && index.trim().parse::<i32>().is_ok()
    {
        return Some(path.trim_end());
    }
    Some(value)
}

fn display_path(entry: &str) -> Option<&str> {
    let (path, suffix) = entry.rsplit_once('.')?;
    (suffix.eq_ignore_ascii_case("FriendlyAppName")
        || suffix.eq_ignore_ascii_case("ApplicationCompany"))
    .then_some(path)
}

fn visit_display_paths(buffer: &mut [u16], mut visit: impl FnMut(&str)) {
    let cache =
        w!("Software\\Classes\\Local Settings\\Software\\Microsoft\\Windows\\Shell\\MuiCache");
    let mut key = HKEY::default();
    let opened =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, cache, None, KEY_QUERY_VALUE, &mut key) };
    if opened != ERROR_SUCCESS {
        return;
    }
    let key = unsafe { Owned::new(key) };
    for index in 0.. {
        let mut len = buffer.len() as u32;
        let name = Some(PWSTR(buffer.as_mut_ptr()));
        let result = unsafe { RegEnumValueW(*key, index, name, &mut len, None, None, None, None) };
        if result != ERROR_SUCCESS {
            break;
        }
        if let Ok(entry) = String::from_utf16(&buffer[..len as usize])
            && let Some(path) = display_path(&entry)
        {
            visit(path);
        }
    }
}

#[cfg(test)]
mod tests;
