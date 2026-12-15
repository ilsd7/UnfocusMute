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

// 직접 조회가 실패한 PID만 변환. 스냅샷 한 번에 파일명마다 String을 할당하지 않음
#[derive(Default)]
pub(super) struct ProcessNames {
    entries: Vec<(u32, usize)>,
    text: Vec<u16>,
}

impl ProcessNames {
    fn push(&mut self, pid: u32, name: &[u16]) {
        self.text.extend_from_slice(name);
        self.entries.push((pid, self.text.len()));
    }

    fn resolve(&self, pid: u32) -> Option<String> {
        self.entries.iter().enumerate().find_map(|(i, &(id, end))| {
            if pid != id {
                return None;
            }
            let start = if i == 0 { 0 } else { self.entries[i - 1].1 };
            normalize_supported_process_name_utf16(&self.text[start..end])
        })
    }
}

#[derive(Default)]
pub struct ProcessNameResolver {
    names: Vec<(u32, Option<String>)>,
    snapshot: Option<ProcessNames>,
}

impl ProcessNameResolver {
    pub(super) fn append_resolved(self, processes: &mut Vec<ProcessInfo>) {
        processes.extend(
            self.names
                .into_iter()
                .filter_map(|(pid, name)| Some(ProcessInfo { pid, name: name? })),
        );
    }

    pub(super) fn clear(&mut self) {
        self.names.clear();
        self.snapshot = None;
    }

    pub fn name(&mut self, pid: u32) -> Option<&str> {
        self.name_with_snapshot_if(pid, || true)
    }

    pub(super) fn name_with_snapshot_if(
        &mut self,
        pid: u32,
        needs_snapshot: impl FnOnce() -> bool,
    ) -> Option<&str> {
        self.name_with(pid, process_image_name, needs_snapshot, || {
            let mut names = ProcessNames::default();
            visit_process_snapshot(None, &mut |pid, name| names.push(pid, name)).ok()?;
            Some(names)
        })
    }

    pub(super) fn name_with(
        &mut self,
        pid: u32,
        direct: impl FnOnce(u32) -> Option<String>,
        needs_snapshot: impl FnOnce() -> bool,
        snapshot: impl FnOnce() -> Option<ProcessNames>,
    ) -> Option<&str> {
        let i = match self.names.binary_search_by_key(&pid, |n| n.0) {
            Ok(i) => return self.names[i].1.as_deref(),
            Err(i) => i,
        };
        let name = match direct(pid) {
            Some(name) => Some(name),
            // 만료된 세션 때문에 생략한 조회는 같은 PID의 다른 세션에서 재시도
            None if self.snapshot.is_none() && !needs_snapshot() => return None,
            None => self
                .snapshot
                .get_or_insert_with(|| snapshot().unwrap_or_default())
                .resolve(pid),
        };
        self.names.insert(i, (pid, name));
        self.names[i].1.as_deref()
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
    collect_processes(processes, normalize_supported_process_name_utf16)
}

pub(super) fn collect_processes(
    processes: &mut Vec<ProcessInfo>,
    mut filename: impl FnMut(&[u16]) -> Option<String>,
) -> Result<bool, AppError> {
    visit_process_snapshot(None, &mut |pid, wide| {
        if let Some(name) = filename(wide) {
            processes.push(ProcessInfo { pid, name })
        }
    })?;
    Ok(true)
}

fn sort_dedup_processes(processes: &mut Vec<ProcessInfo>) {
    processes.sort_unstable_by(|a, b| (&a.name, a.pid).cmp(&(&b.name, b.pid)));
    processes.dedup();
}

fn visit_process_snapshot(
    only_pid: Option<u32>,
    visit: &mut dyn FnMut(u32, &[u16]),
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
                let name = &entry.szExeFile;
                let len = name.iter().position(|&c| c == 0).unwrap_or(name.len());
                visit(pid, &name[..len]);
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
    with_process_image(pid, normalize_supported_process_name_utf16)
}

pub(super) fn with_process_image<T>(pid: u32, use_path: impl Fn(&[u16]) -> Option<T>) -> Option<T> {
    let mut output = None;
    visit_image_path(pid, &mut |path| output = use_path(path))?;
    output
}

fn visit_image_path(pid: u32, visit: &mut dyn FnMut(&[u16])) -> Option<()> {
    let handle =
        unsafe { Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?) };
    let mut read = |buffer: &mut [u16]| -> windows::core::Result<_> {
        let mut len = u32::try_from(buffer.len()).expect("process image buffer length fits in u32");
        unsafe {
            QueryFullProcessImageNameW(
                *handle,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut len,
            )
        }?;
        visit(&buffer[..len as usize]);
        Ok(())
    };
    match read(&mut [0; PROCESS_IMAGE_BUFFER_LEN]) {
        Err(error) if error.code() == HRESULT::from_win32(ERROR_INSUFFICIENT_BUFFER.0) => {
            read(&mut vec![0; MAX_PROCESS_IMAGE_BUFFER_LEN]).ok()
        }
        result => result.ok(),
    }
}

fn process_name_from_snapshot(target_pid: u32) -> Option<String> {
    let mut name = None;
    let _ = visit_process_snapshot(Some(target_pid), &mut |_, found| {
        name = normalize_supported_process_name_utf16(found)
    });
    name
}

#[cfg(test)]
mod tests;
