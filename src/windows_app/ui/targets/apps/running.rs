use super::{AppInfo, Request, Source, installed, resources, same_path};
use crate::config::normalize_supported_process_name_utf16;
use crate::windows_app::process::{
    ProcessInfo, ProcessList, collect_processes, with_process_image,
};
use std::{borrow::Cow, sync::Arc};

pub(super) fn refresh(batch: &mut [Request], size: i32, retry: bool) {
    let mut processes = ProcessList::default();
    let (_, error) = processes.refresh(|rows| {
        let mut ascii = Vec::new();
        collect_processes(rows, |wide| registered_name(batch, wide, &mut ascii))
    });
    if error.is_some() {
        return;
    }
    let _com = crate::windows_app::com::ComApartment::sta().ok();
    let mut stopped = resolve(
        batch,
        &processes.rows,
        size,
        retry,
        image_path,
        resources::read,
    );
    installed::find(&mut stopped, size);
}

pub(super) fn registered_name(
    entries: &[Request],
    wide: &[u16],
    ascii: &mut Vec<u8>,
) -> Option<String> {
    let name;
    let key = if wide
        .iter()
        .all(|&c| c < 128 && !matches!(c, 0 | 0x2f | 0x5c))
    {
        ascii.clear();
        ascii.extend(wide.iter().map(|&c| (c as u8).to_ascii_lowercase()));
        ascii.as_slice()
    } else {
        name = normalize_supported_process_name_utf16(wide)?;
        name.as_bytes()
    };
    let index = entries
        .binary_search_by(|r| r.name.as_bytes().cmp(key))
        .ok()?;
    Some(entries[index].name.to_string())
}

fn image_path(pid: u32, name: &str) -> Option<Vec<u16>> {
    with_process_image(pid, |path| {
        // 스냅샷을 읽고 나서 PID가 다른 앱에 재사용될 수 있음
        (normalize_supported_process_name_utf16(path)?.as_str() == name)
            .then(|| path.iter().copied().chain([0]).collect())
    })
}

impl Request {
    fn refresh_path<'a>(
        &mut self,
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
            self.app.take_if(|app| !same_path(&app.source.path, &found));
            if path.as_ref().is_some_and(|p| !same_path(p, &found)) {
                return None;
            }
            path = Some(found);
        }
        if incomplete {
            return None;
        }
        if let Some(app) = &self.app
            && app.source.size == size
            && !(retry && (app.name.is_none() || app.icon.is_none()))
        {
            return None;
        }
        path.or_else(|| {
            self.app
                .as_ref()
                .map(|app| Cow::Owned(app.source.path.clone()))
        })
    }
}

pub(super) fn resolve<'a>(
    requests: &'a mut [Request],
    mut processes: &[ProcessInfo],
    size: i32,
    retry: bool,
    mut path_for: impl FnMut(u32, &str) -> Option<Vec<u16>>,
    mut read: impl FnMut(Source, Option<&AppInfo>) -> Option<AppInfo>,
) -> Vec<&'a mut Request> {
    let mut stopped = Vec::new();
    let mut shared = Vec::<&Arc<AppInfo>>::new();
    let mut paths = Vec::new();
    for group in requests.chunk_by_mut(|a, b| a.name == b.name) {
        let multiple = group.len() > 1;
        let name = group[0].name.as_ref();
        // 등록된 이름만 남긴 스냅샷이므로 양쪽을 파일명순으로 한 번만 순회
        let count = processes.iter().take_while(|p| p.name == name).count();
        let (rows, rest) = processes.split_at(count);
        processes = rest;

        // 등록 목록은 파일명과 PID 순이라 같은 이름끼리는 PID 없는 등록이 맨 앞에 옴
        // 파일명으로 조회한 실행 경로를 PID별로 다시 읽지 않도록 이번 조회에서만 공유
        paths.clear();
        if multiple && group[0].pid.is_none() {
            paths.extend(rows.iter().map(|p| path_for(p.pid, name)));
        }
        shared.clear();
        for request in group {
            let range = match request.pid {
                None => 0..rows.len(),
                Some(pid) => rows
                    .binary_search_by_key(&pid, |p| p.pid)
                    .map_or(0..0, |i| i..i + 1),
            };
            if range.is_empty() && request.app.is_none() {
                if retry {
                    stopped.push(request);
                }
                continue;
            }
            let images = range.map(|i| match paths.get(i) {
                None => path_for(rows[i].pid, &rows[i].name).map(Cow::Owned),
                Some(path) => path.as_deref().map(Cow::Borrowed),
            });
            if let Some(path) = request.refresh_path(images, size, retry) {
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
