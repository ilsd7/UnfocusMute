mod installed;
mod resources;
mod running;

use super::super::{AppWindow, RowChange, prelude::*};
use crate::config::TargetProcess;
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

// 갱신할 내용이 없는 항목은 이전 조회 결과를 그대로 공유
#[inline(always)]
pub(super) fn same_info(a: Option<&Arc<AppInfo>>, b: Option<&Arc<AppInfo>>) -> bool {
    a.map(Arc::as_ptr) == b.map(Arc::as_ptr)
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
        let Some(change) = RowChange::between(old.len(), new.len(), |i, j| {
            old[i].identity() == new[j].identity()
        }) else {
            return;
        };
        let added = change
            .inserted(new.len())
            .map(|index| {
                let target = &new[index];
                match super::locate(old, target.identity(), index) {
                    Some(i) => self.entries[i].clone(),
                    None => Request {
                        name: target.name.as_ref().into(),
                        pid: target.pid,
                        app: None,
                    },
                }
            })
            .collect::<Vec<_>>();
        self.entries.splice(change.removed(), added);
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
        if self.needs_refresh() {
            return false;
        }
        if self
            .entries
            .iter()
            .zip(&requests)
            .all(|(a, b)| same_info(a.app.as_ref(), b.app.as_ref()))
        {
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
            running::refresh(&mut batch, size, retry);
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
        let received = list.apps.receive();
        list.apps.request(self.hwnd);
        if received {
            self.display_target_apps();
        }
    }

    fn display_target_apps(&mut self) {
        let list = &mut self.target_list;
        // 목록 상자에서 행 추가에 실패했다면 누락된 행도 다시 시도
        let mut rebuild = list.rows.len() != self.config.targets.len();
        for row in &mut list.rows {
            let app = list.apps.get(row.index);
            if same_info(row.app.as_ref(), app) {
                continue;
            }
            // 이름이 바뀔 때만 목록 상자의 접근성 텍스트와 행 높이를 다시 설정
            if row.app_name() != app.and_then(|a| a.name.as_deref()) {
                rebuild = true;
            } else {
                row.app = app.cloned();
            }
        }
        if rebuild {
            self.rebuild_target_list();
        } else {
            list.redraw();
        }
    }
}

#[cfg(test)]
mod tests;
