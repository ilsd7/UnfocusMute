mod foreground;
pub use foreground::foreground_pid;
pub(crate) use foreground::{gui_thread_info, observed_foreground_pid, window_process};

use super::error::{AppError, Context};
use crate::config::normalize_supported_process_name_utf16;
use std::mem::size_of;
use windows::Win32::Foundation::{
    ERROR_INSUFFICIENT_BUFFER, ERROR_NO_MORE_FILES, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    QueryFullProcessImageNameW, WaitForSingleObject,
};
use windows::core::{HRESULT, Owned, PWSTR};

const EXPECTED_PROCESS_COUNT: usize = 128;
const PROCESS_IMAGE_BUFFER_LEN: usize = 1024;
const MAX_PROCESS_IMAGE_BUFFER_LEN: usize = 32_768;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
}

pub(crate) struct ProcessLifetime(Owned<HANDLE>);

impl ProcessLifetime {
    pub(crate) fn open(pid: u32) -> windows::core::Result<Self> {
        Ok(Self(unsafe {
            Owned::new(OpenProcess(PROCESS_SYNCHRONIZE, false, pid)?)
        }))
    }

    pub(crate) fn handle(&self) -> HANDLE {
        *self.0
    }

    pub(crate) fn has_exited(&self) -> bool {
        // PID는 재사용될 수 있어 종료 여부는 처음 열어 둔 프로세스 핸들로 확인
        unsafe { WaitForSingleObject(self.handle(), 0) == WAIT_OBJECT_0 }
    }

    pub(crate) fn is_running(&self) -> bool {
        unsafe { WaitForSingleObject(self.handle(), 0) == WAIT_TIMEOUT }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum ListCoverage {
    #[default]
    Unread,
    Complete,
    Partial,
    Failed,
}

#[derive(Default)]
pub(crate) struct ProcessList {
    pub(crate) rows: Vec<ProcessInfo>,
    scratch: Vec<ProcessInfo>,
    pub(crate) coverage: ListCoverage,
}

type ProcessNames = std::collections::HashMap<u32, String>;

#[derive(Default)]
pub struct ProcessNameResolver {
    names: std::collections::HashMap<u32, Option<String>>,
    snapshot: Option<ProcessNames>,
}

impl ProcessNameResolver {
    pub fn name(&mut self, pid: u32) -> Option<&str> {
        self.name_with_snapshot_if(pid, || true)
    }

    pub(super) fn name_with_snapshot_if(
        &mut self,
        pid: u32,
        needs_snapshot: impl FnOnce() -> bool,
    ) -> Option<&str> {
        self.name_with(pid, process_image_name, needs_snapshot, || {
            index_snapshot(|visit| visit_process_snapshot(None, visit)).ok()
        })
    }

    pub(super) fn name_with(
        &mut self,
        pid: u32,
        direct: impl FnOnce(u32) -> Option<String>,
        needs_snapshot: impl FnOnce() -> bool,
        snapshot: impl FnOnce() -> Option<ProcessNames>,
    ) -> Option<&str> {
        use std::collections::hash_map::Entry;

        let name = match self.names.entry(pid) {
            Entry::Occupied(known) => known.into_mut(),
            Entry::Vacant(slot) => {
                let name = match direct(pid) {
                    Some(name) => Some(name),
                    // 만료된 세션 때문에 생략한 조회는 캐시에 남기지 않고 같은 PID의 다른 세션에서 재시도
                    None if self.snapshot.is_none() && !needs_snapshot() => return None,
                    None => self
                        .snapshot
                        .get_or_insert_with(|| snapshot().unwrap_or_default())
                        .remove(&pid),
                };
                slot.insert(name)
            }
        };
        name.as_deref()
    }
}

impl ProcessList {
    pub(crate) fn refresh(
        &mut self,
        collect: impl FnOnce(&mut Vec<ProcessInfo>) -> Result<bool, AppError>,
    ) -> (bool, Option<AppError>) {
        self.scratch.reserve(self.rows.len());
        let result = collect(&mut self.scratch);
        self.coverage = match result {
            Ok(true) => ListCoverage::Complete,
            Ok(false) => ListCoverage::Partial,
            Err(_) => ListCoverage::Failed,
        };
        if result.is_ok() {
            sort_dedup_processes(&mut self.scratch);
        } else {
            self.scratch.clear();
        }
        let changed = self.rows != self.scratch;
        if changed {
            std::mem::swap(&mut self.rows, &mut self.scratch);
        }
        self.scratch.clear();
        (changed, result.err())
    }
}

pub(crate) fn collect_process_snapshot(processes: &mut Vec<ProcessInfo>) -> Result<bool, AppError> {
    processes.reserve(EXPECTED_PROCESS_COUNT);
    visit_process_snapshot(None, &mut |pid, name| {
        processes.push(ProcessInfo { pid, name })
    })?;
    Ok(true)
}

fn sort_dedup_processes(processes: &mut Vec<ProcessInfo>) {
    processes.sort_unstable_by(|a, b| (&a.name, a.pid).cmp(&(&b.name, b.pid)));
    processes.dedup();
}

fn index_snapshot<E>(
    enumerate: impl FnOnce(&mut dyn FnMut(u32, String)) -> Result<(), E>,
) -> Result<ProcessNames, E> {
    let mut names = ProcessNames::new();
    enumerate(&mut |pid, name| {
        names.entry(pid).or_insert(name);
    })?;
    Ok(names)
}

fn visit_process_snapshot(
    only_pid: Option<u32>,
    visit: &mut dyn FnMut(u32, String),
) -> Result<(), AppError> {
    if only_pid == Some(0) {
        return Ok(());
    }
    unsafe {
        let snapshot = Owned::new(
            CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).context("CreateToolhelp32Snapshot")?,
        );

        let mut entry = PROCESSENTRY32W {
            dwSize: u32::try_from(size_of::<PROCESSENTRY32W>())
                .expect("PROCESSENTRY32W size fits in u32"),
            ..Default::default()
        };

        Process32FirstW(*snapshot, &mut entry).context("Process32FirstW")?;

        loop {
            let pid = entry.th32ProcessID;
            if pid != 0 && only_pid.is_none_or(|wanted| wanted == pid) {
                if let Some(name) = normalize_supported_process_name_utf16(&entry.szExeFile) {
                    visit(pid, name);
                }
                if only_pid.is_some() {
                    break;
                }
            }

            match Process32NextW(*snapshot, &mut entry) {
                Ok(()) => continue,
                Err(error) if error.code() == HRESULT::from_win32(ERROR_NO_MORE_FILES.0) => break,
                Err(error) => return Err(error).context("Process32NextW"),
            }
        }

        Ok(())
    }
}

pub fn process_name(pid: u32) -> Option<String> {
    process_image_name(pid).or_else(|| process_name_from_snapshot(pid))
}

fn process_image_name(pid: u32) -> Option<String> {
    let handle =
        unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?) };
    let read = |buffer: &mut [u16]| -> windows::core::Result<_> {
        let mut len = u32::try_from(buffer.len()).expect("process image buffer length fits in u32");
        unsafe {
            QueryFullProcessImageNameW(
                *handle,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut len,
            )
        }?;
        Ok(normalize_supported_process_name_utf16(
            &buffer[..len as usize],
        ))
    };
    match read(&mut [0; PROCESS_IMAGE_BUFFER_LEN]) {
        Err(error) if error.code() == HRESULT::from_win32(ERROR_INSUFFICIENT_BUFFER.0) => {
            read(&mut vec![0; MAX_PROCESS_IMAGE_BUFFER_LEN]).ok()?
        }
        result => result.ok()?,
    }
}

fn process_name_from_snapshot(target_pid: u32) -> Option<String> {
    let mut name = None;
    let _ = visit_process_snapshot(Some(target_pid), &mut |_, found| name = Some(found));
    name
}

#[cfg(test)]
mod tests;
