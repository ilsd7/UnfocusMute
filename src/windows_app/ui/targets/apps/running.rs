use super::{AppInfo, Request, Source, installed, resources, same_path};
use crate::config::normalize_supported_process_name_utf16;
use crate::windows_app::process::{visit_process_snapshot, with_process_image};
use std::{borrow::Cow, sync::Arc};

pub(super) fn refresh(batch: &mut [Request], size: i32, retry: bool) {
    // 파일명을 복사하는 대신 같은 이름의 첫 등록 위치와 PID만 보관
    let mut processes = Vec::new();
    let mut ascii = [0; windows::Win32::Foundation::MAX_PATH as usize];
    let result = visit_process_snapshot(None, &mut |pid, file| {
        if let Some(index) = registered_index(batch, file, &mut ascii) {
            processes.push((index, pid));
        }
    });
    if result.is_err() {
        return;
    }
    processes.sort_unstable();
    processes.dedup();
    let _com = crate::windows_app::com::ComApartment::sta().ok();
    let mut stopped = resolve(batch, &processes, size, retry, image_path, resources::read);
    installed::find(&mut stopped, size);
}

fn ascii_filename<'a>(wide: &[u16], buffer: &'a mut [u8]) -> Option<&'a [u8]> {
    let name = buffer.get_mut(..wide.len())?;
    for (byte, &unit) in name.iter_mut().zip(wide) {
        if unit >= 128 || matches!(unit, 0 | 0x2f | 0x5c) {
            return None;
        }
        *byte = (unit as u8).to_ascii_lowercase();
    }
    Some(name)
}

pub(super) fn registered_index(
    entries: &[Request],
    wide: &[u16],
    buffer: &mut [u8],
) -> Option<usize> {
    let name;
    let key = if let Some(ascii) = ascii_filename(wide, buffer) {
        ascii
    } else {
        name = normalize_supported_process_name_utf16(wide)?;
        name.as_bytes()
    };
    let first = entries.partition_point(|r| r.name.as_bytes() < key);
    (entries.get(first)?.name.as_bytes() == key).then_some(first)
}

fn image_path(pid: u32, name: &str) -> Option<Vec<u16>> {
    with_process_image(pid, |path| {
        // 스냅샷을 읽고 나서 PID가 다른 앱에 재사용될 수 있음
        (normalize_supported_process_name_utf16(path)?.as_str() == name)
            .then(|| path.iter().copied().chain([0]).collect())
    })
}

fn refresh_path<'a>(
    cached: &mut Option<Arc<AppInfo>>,
    paths: impl Iterator<Item = Option<Cow<'a, [u16]>>>,
    size: i32,
    retry: bool,
) -> Option<Cow<'a, [u16]>> {
    let mut path: Option<Cow<'_, [u16]>> = None;
    let mut incomplete = false;
    for found in paths {
        let Some(found) = found else {
            incomplete = true;
            continue;
        };
        // 경로가 달라졌다고 확인된 경우에만 기존 정보를 버림
        cached.take_if(|app| !same_path(&app.source.path, &found));
        if path.as_ref().is_some_and(|p| !same_path(p, &found)) {
            return None;
        }
        path = Some(found);
    }
    if incomplete {
        return None;
    }
    if let Some(app) = cached.as_ref()
        && app.source.size == size
        && !(retry && (app.name.is_none() || app.icon.is_none()))
    {
        return None;
    }
    path.or_else(|| {
        cached
            .as_ref()
            .map(|app| Cow::Owned(app.source.path.clone()))
    })
}

pub(super) fn resolve<'a>(
    requests: &'a mut [Request],
    mut processes: &[(usize, u32)],
    size: i32,
    retry: bool,
    mut path_for: impl FnMut(u32, &str) -> Option<Vec<u16>>,
    mut read: impl FnMut(Source, Option<&AppInfo>) -> Option<AppInfo>,
) -> Vec<&'a mut Request> {
    let mut stopped = Vec::new();
    let mut shared = Vec::<&Arc<AppInfo>>::new();
    let mut paths = Vec::new();
    let mut first = 0;
    for group in requests.chunk_by_mut(|a, b| a.name == b.name) {
        let multiple = group.len() > 1;
        let name = group[0].name.as_ref();
        let count = processes.iter().take_while(|&&(i, _)| i == first).count();
        let (rows, rest) = processes.split_at(count);
        processes = rest;
        first += group.len();

        // 등록 목록은 파일명과 PID 순이라 같은 이름끼리는 PID 없는 등록이 맨 앞에 옴
        // 파일명으로 조회한 실행 경로를 PID별로 다시 읽지 않도록 이번 조회에서만 공유
        paths.clear();
        if multiple && group[0].pid.is_none() {
            paths.extend(rows.iter().map(|&(_, pid)| path_for(pid, name)));
        }
        shared.clear();
        for request in group {
            let range = match request.pid {
                None => 0..rows.len(),
                Some(pid) => rows
                    .binary_search_by_key(&pid, |&(_, id)| id)
                    .map_or(0..0, |i| i..i + 1),
            };
            if range.is_empty() && request.app.is_none() {
                if retry {
                    stopped.push(request);
                }
                continue;
            }
            let images = range.map(|i| match paths.get(i) {
                None => path_for(rows[i].1, &request.name).map(Cow::Owned),
                Some(path) => path.as_deref().map(Cow::Borrowed),
            });
            if let Some(path) = refresh_path(&mut request.app, images, size, retry) {
                let old = request.app.as_deref();
                let same = |app: &&Arc<AppInfo>| same_path(&app.source.path, &path);
                let cached = shared.iter().copied().find(same);
                let updated = cached.cloned().or_else(|| {
                    let source = Source {
                        path: path.into_owned(),
                        size,
                    };
                    read(source, old).map(Arc::new)
                });
                if let Some(app) = updated.filter(|app| old.is_none_or(|old| app.improves(old))) {
                    request.app = Some(app);
                }
            }
            if multiple
                && let Some(app) = &request.app
                && app.source.size == size
                && shared.last().is_none_or(|last| !Arc::ptr_eq(last, app))
            {
                shared.push(app);
            }
        }
    }
    stopped
}
