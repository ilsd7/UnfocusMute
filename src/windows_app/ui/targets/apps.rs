mod installed;
mod resources;

use super::super::{AppWindow, prelude::*};
use crate::config::{TargetProcess, normalize_supported_process_name_utf16};
use crate::windows_app::process::{
    ProcessInfo, ProcessList, collect_process_snapshot, with_process_image,
};
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

pub(super) const ICON_SIZE: i32 = 24;
const REFRESH_INTERVAL: Duration = Duration::from_secs(8);
const RETRY_INTERVAL: Duration = Duration::from_secs(60);

struct Source {
    path: Vec<u16>,
    size: i32,
}

fn same_path(a: &[u16], b: &[u16]) -> bool {
    use windows::Win32::Globalization::{CSTR_EQUAL, CompareStringOrdinal};
    a == b || unsafe { CompareStringOrdinal(a, b, true) == CSTR_EQUAL }
}

pub(super) struct AppInfo {
    source: Source,
    pub(super) name: Option<String>,
    icon: Option<AppIcon>,
}

struct AppIcon(Owned<HICON>);

// 추출하거나 복사한 전용 핸들. UI 스레드에서만 그리며 마지막 참조가 해제될 때 파기함
unsafe impl Send for AppIcon {}
unsafe impl Sync for AppIcon {}

impl AppInfo {
    fn improves(&self, old: &Self) -> bool {
        (old.name.is_none() || self.name.is_some())
            && (old.icon.is_none() || self.icon.is_some())
            && (self.name.is_some() != old.name.is_some()
                || self.icon.is_some() != old.icon.is_some()
                || self.source.size != old.source.size)
    }

    pub(super) fn icon(&self) -> Option<HICON> {
        self.icon.as_ref().map(|icon| *icon.0)
    }
}

#[derive(Clone)]
struct Request {
    name: Arc<str>,
    pid: Option<u32>,
    app: Option<Arc<AppInfo>>,
}

#[derive(Default)]
pub(super) struct AppCatalog {
    // 화면 표시 순서가 아닌 정렬된 설정 목록의 인덱스를 사용
    entries: Vec<Request>,
    pending: Option<JoinHandle<Vec<Request>>>,
    next: Option<(Instant, i32)>,
    retry_at: Option<Instant>,
}

impl AppCatalog {
    pub(super) fn get(&self, index: usize) -> Option<&Arc<AppInfo>> {
        self.entries[index].app.as_ref()
    }

    pub(super) fn sync_targets(&mut self, old: &[TargetProcess], new: &[TargetProcess]) {
        let same = |(a, b): (&TargetProcess, &TargetProcess)| a.identity() == b.identity();
        if old.len() == new.len() && old.iter().zip(new).all(same) {
            return;
        }
        self.entries = new
            .iter()
            .enumerate()
            .map(|(index, target)| {
                if let Some(i) = super::locate(old, target.identity(), index) {
                    return self.entries[i].clone();
                }
                Request {
                    name: target.name.as_ref().into(),
                    pid: target.pid,
                    app: None,
                }
            })
            .collect();
        self.next = None;
    }

    pub(super) fn needs_refresh(&self) -> bool {
        self.next.is_none()
    }

    fn receive(&mut self) -> bool {
        self.pending
            .take_if(|w| w.is_finished())
            .and_then(|w| w.join().ok())
            .is_some_and(|batch| self.apply(batch))
    }

    fn apply(&mut self, requests: Vec<Request>) -> bool {
        // 조회 중 등록이 바뀌면 이전 인덱스로 들어온 결과를 버림
        let key = |r: &Request| r.app.as_ref().map(Arc::as_ptr);
        if self.needs_refresh() || self.entries.iter().map(key).eq(requests.iter().map(key)) {
            return false;
        }
        self.entries = requests;
        true
    }

    fn retry_due(&self, now: Instant) -> bool {
        self.needs_refresh() || self.retry_at.is_none_or(|at| now >= at)
    }

    fn request(&mut self, hwnd: HWND) {
        let now = Instant::now();
        let size = px(ICON_SIZE).max(1);
        let due = self
            .next
            .is_none_or(|(at, old_size)| now >= at || size != old_size);
        if !due || self.pending.is_some() || self.entries.is_empty() {
            return;
        }
        let retry = self.retry_due(now);
        let mut batch = self.entries.clone();
        let worker = Builder::new().spawn(move || {
            let mut processes = ProcessList::default();
            let (_, error) = processes.refresh(collect_process_snapshot);
            if error.is_some() {
                return batch;
            }
            let _com = crate::windows_app::com::ComApartment::sta().ok();
            let rows = &processes.rows;
            let mut stopped = resolve(&mut batch, rows, size, retry, image_path, resources::read);
            installed::find(&mut stopped, size);
            batch
        });
        if let Ok(worker) = worker {
            if retry {
                self.retry_at = Some(now + RETRY_INTERVAL);
            }
            self.next = Some((now + REFRESH_INTERVAL, size));
            self.pending = Some(worker);
            // 작업 스레드는 창 핸들을 보관하지 않음. 첫 확인보다 늦은 결과는 기존 1초 타이머에서 처리
            unsafe { SetTimer(Some(hwnd), TARGET_APPS_TIMER_ID, 80, None) };
        }
    }
}

impl AppWindow {
    pub(in super::super) fn refresh_target_apps(&mut self) {
        let list = &mut self.target_list;
        if list.deferred
            || list.drag.is_some()
            || self.minimized
            || self.interactive_resize
            || !self.runtime.is_running()
            || !unsafe { IsWindowVisible(self.hwnd) }.as_bool()
        {
            return;
        }
        let changed = list.apps.receive();
        list.apps.request(self.hwnd);
        if changed {
            self.rebuild_target_list();
        }
    }
}

fn image_path(pid: u32, name: &str) -> Option<Vec<u16>> {
    with_process_image(pid, |path| {
        // 스냅샷을 읽고 나서 PID가 다른 앱에 재사용될 수 있음
        (normalize_supported_process_name_utf16(path)?.as_str() == name)
            .then(|| path.iter().copied().chain([0]).collect())
    })
}

impl Request {
    fn source(
        &mut self,
        paths: impl Iterator<Item = Option<Vec<u16>>>,
        size: i32,
        retry: bool,
    ) -> Option<Source> {
        let mut path: Option<Vec<u16>> = None;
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
        if let Some(app) = &self.app {
            if app.source.size == size && !(retry && (app.name.is_none() || app.icon.is_none())) {
                return None;
            }
            path.get_or_insert_with(|| app.source.path.clone());
        }
        Some(Source { path: path?, size })
    }
}

fn resolve<'a>(
    requests: &'a mut [Request],
    processes: &[ProcessInfo],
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
        let start = processes.partition_point(|p| p.name.as_str() < name);
        let rest = &processes[start..];
        let rows = &rest[..rest.partition_point(|p| p.name == name)];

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
            let exact = request.pid.is_some();
            let images = range.map(|i| match paths.get_mut(i) {
                None => path_for(rows[i].pid, &rows[i].name),
                Some(path) if exact => path.take(),
                Some(path) => path.clone(),
            });
            if let Some(source) = request.source(images, size, retry) {
                let old = request.app.as_deref();
                let same = |app: &&Arc<AppInfo>| same_path(&app.source.path, &source.path);
                let cached = shared.iter().copied().find(same);
                let updated = cached.cloned().or_else(|| read(source, old).map(Arc::new));
                if let Some(app) = updated.filter(|app| old.is_none_or(|old| app.improves(old))) {
                    request.app = Some(app);
                }
            }
            if multiple
                && let Some(app) = &request.app
                && app.source.size == size
            {
                shared.push(app);
            }
        }
    }
    stopped
}

#[cfg(test)]
mod tests;
