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

#[derive(PartialEq)]
struct Source {
    path: Vec<u16>,
    size: i32,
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
            resolve(&mut batch, rows, size, retry, image_path, resources::read);
            if retry {
                installed::find(&mut stopped_apps(&mut batch, rows), size);
            }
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

fn stopped_apps<'a>(requests: &'a mut [Request], rows: &[ProcessInfo]) -> Vec<&'a mut Request> {
    requests
        .iter_mut()
        .filter(|r| r.app.is_none() && r.matches(rows).is_empty())
        .collect()
}

impl Request {
    // ProcessList는 파일명, PID 순으로 정렬됨. PID 등록은 해당 프로세스 하나만 검사
    fn matches<'a>(&self, rows: &'a [ProcessInfo]) -> &'a [ProcessInfo] {
        let name = self.name.as_ref();
        let key = (name, self.pid.unwrap_or(0));
        let start = rows.partition_point(|p| (p.name.as_str(), p.pid) < key);
        let rest = &rows[start..];
        let matches = |p: &&ProcessInfo| p.name == name && self.pid.is_none_or(|pid| p.pid == pid);
        &rest[..rest.iter().take_while(matches).count()]
    }

    fn source_to_read(
        &mut self,
        rows: &[ProcessInfo],
        size: i32,
        retry: bool,
        path_for: &mut impl FnMut(u32, &str) -> Option<Vec<u16>>,
    ) -> Option<Source> {
        let mut path = None;
        let mut unavailable = false;
        for row in self.matches(rows) {
            let Some(found) = path_for(row.pid, &self.name) else {
                unavailable = true;
                continue;
            };
            // 경로가 달라졌다고 확인된 경우에만 기존 정보를 버림
            self.app.take_if(|app| app.source.path != found);
            if path.as_ref().is_some_and(|p| p != &found) {
                return None;
            }
            path = Some(found);
        }
        if unavailable {
            return None;
        }
        if let Some(app) = &self.app {
            let incomplete = app.name.is_none() || app.icon.is_none();
            if app.source.size == size && !(retry && incomplete) {
                return None;
            }
            path.get_or_insert_with(|| app.source.path.clone());
        }
        Some(Source { path: path?, size })
    }
}

fn resolve(
    requests: &mut [Request],
    processes: &[ProcessInfo],
    size: i32,
    retry: bool,
    mut path_for: impl FnMut(u32, &str) -> Option<Vec<u16>>,
    mut read: impl FnMut(Source, Option<&AppInfo>) -> Option<AppInfo>,
) {
    for index in 0..requests.len() {
        let (prior, rest) = requests.split_at_mut(index);
        let request = &mut rest[0];
        let Some(source) = request.source_to_read(processes, size, retry, &mut path_for) else {
            continue;
        };
        // 같은 파일명으로 등록된 여러 PID는 경로까지 일치할 때만 아이콘을 공유
        let shared = prior
            .iter()
            .rev()
            .take_while(|r| r.name == request.name)
            .filter_map(|r| r.app.as_ref())
            .find(|app| app.source == source);
        let old = request.app.as_deref();
        let better = |app: &AppInfo| old.is_none_or(|old| app.improves(old));
        let updated = match shared {
            Some(app) => better(app).then(|| app.clone()),
            None => read(source, old).filter(better).map(Arc::new),
        };
        if let Some(app) = updated {
            request.app = Some(app);
        }
    }
}

#[cfg(test)]
mod tests;
