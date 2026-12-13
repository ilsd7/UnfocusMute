mod handoff;

pub(super) use handoff::{
    MONITOR_PAUSED, MONITOR_RUNNING, handoff_successor_is_valid, request_monitor_state,
    update_legacy_pause,
};
use handoff::{ReleaseVersion, check_existing_window_response, handoff_version, monitor_pause};

use super::constants::{ID_QUIT, MAIN_WINDOW_CLASS_NAME_PREFIX};
use super::win32::{dispatch_message, post_command, to_wide};
use crate::config::cached_config_file_path;
use crate::windows_app::error::{AppError, Context, Result, last_error};
use crate::windows_app::process::{self, ProcessLifetime};
use std::cmp::Ordering;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenMutexW, ReleaseMutex, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, FindWindowW, GUI_INMENUMODE, GUI_POPUPMENUMODE, GUI_SYSTEMMENUMODE,
    GW_ENABLEDPOPUP, GetLastActivePopup, GetWindow, GetWindowThreadProcessId, IsWindowVisible, MSG,
    MsgWaitForMultipleObjects, PM_REMOVE, PeekMessageW, QS_ALLINPUT, SW_RESTORE,
    SetForegroundWindow, ShowWindow, ShowWindowAsync, WM_QUIT,
};
use windows::core::{Owned, PCWSTR, w};

const HANDOFF_TIMEOUT_MS: u32 = 5_000;

pub(super) struct InstanceNames {
    mutex: Vec<u16>,
    pub(super) main_window: Vec<u16>,
    pub(super) first_run_window: Vec<u16>,
}

impl InstanceNames {
    pub(super) fn current() -> Self {
        Self::new(
            cached_config_file_path()
                .ok()
                .and_then(Path::parent)
                .map_or_else(|| fnv1a("default".bytes()), hash_path),
        )
    }

    fn new(scope: u64) -> Self {
        let name = |prefix: &str| to_wide(&format!("{prefix}{scope:016x}"));
        Self {
            mutex: name("Local\\UnfocusMute.SingleInstance."),
            main_window: name(MAIN_WINDOW_CLASS_NAME_PREFIX),
            first_run_window: name("UnfocusMuteLanguagePrompt."),
        }
    }
}

struct ExistingInstance {
    hwnd: HWND,
    thread_id: u32,
    process: ProcessLifetime,
    version: ReleaseVersion,
}

impl ExistingInstance {
    fn owns_window(&self) -> bool {
        unsafe { GetWindowThreadProcessId(self.hwnd, None) == self.thread_id }
    }

    fn can_request_quit(&self) -> bool {
        self.owns_window()
            && !self.process.has_exited()
            && existing_ui_allows_handoff(self).unwrap_or(false)
    }
}

pub(super) struct StartupLease {
    mutex: Owned<HANDLE>,
    owns_startup_lock: bool,
    replacement: Option<ExistingInstance>,
}

pub(super) enum Startup {
    Ready(StartupLease),
    Handled,
    InProgress,
}

pub(super) enum Handoff {
    Fresh,
    Replaced(bool),
    Blocked(HWND),
}

impl StartupLease {
    fn check_existing_instance(
        mut self,
        main_window_class: &[u16],
        legacy_setup_possible: bool,
    ) -> Result<Startup> {
        let Some(hwnd) = find_window_by_class(main_window_class) else {
            return Ok(if legacy_setup_possible {
                Startup::InProgress
            } else {
                Startup::Ready(self)
            });
        };
        if let Some((thread_id, process_id)) = process::window_process(hwnd)
            && let Some(version) = handoff_version(process_id, Ordering::Less)
        {
            let process = ProcessLifetime::open(process_id).context("open existing app process")?;
            self.replacement = Some(ExistingInstance {
                hwnd,
                thread_id,
                process,
                version,
            });
            return Ok(Startup::Ready(self));
        }
        show_existing_window(hwnd);
        Ok(Startup::Handled)
    }

    pub(super) fn ready_for_replacement(&self) -> Result<bool> {
        if let Some(existing) = &self.replacement
            && !existing.process.has_exited()
        {
            if !existing_ui_allows_handoff(existing)? {
                show_existing_window(existing.hwnd);
                return Ok(false);
            }
            check_existing_window_response(existing)?;
        }
        Ok(true)
    }

    pub(super) fn replacement_window(&self) -> Option<HWND> {
        self.replacement.as_ref().map(|existing| existing.hwnd)
    }

    pub(super) fn finish_replacement(
        &mut self,
        mut monitor_state: impl FnMut(HWND) -> (Option<usize>, Option<bool>),
    ) -> Result<Handoff> {
        let Some(existing) = self.replacement.take() else {
            return Ok(Handoff::Fresh);
        };
        let mut paused = false;
        let mut request_quit = || {
            if !existing.can_request_quit() {
                return false;
            }
            let (reply, legacy_pause) = monitor_state(existing.hwnd);
            let Some(value) = monitor_pause(existing.version, reply, legacy_pause) else {
                return false;
            };
            paused = value;
            reply.is_some()
                && existing.can_request_quit()
                && post_command(existing.hwnd, ID_QUIT).is_ok()
        };
        let exited = if request_quit() {
            wait_for_exit(&existing, request_quit)?
        } else {
            existing.process.has_exited()
        };
        Ok(if exited {
            Handoff::Replaced(paused)
        } else {
            Handoff::Blocked(existing.hwnd)
        })
    }

    pub(super) fn release_startup_lock(&mut self) {
        if self.owns_startup_lock && unsafe { ReleaseMutex(*self.mutex) }.is_ok() {
            self.owns_startup_lock = false;
        }
    }
}

impl Drop for StartupLease {
    fn drop(&mut self) {
        self.release_startup_lock();
    }
}

pub(super) fn acquire(names: &InstanceNames) -> Result<Startup> {
    let mutex = unsafe {
        CreateMutexW(None, false, PCWSTR(names.mutex.as_ptr())).context("create app mutex")?
    };
    let mutex_existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    let mutex = unsafe { Owned::new(mutex) };
    let deadline = Instant::now() + Duration::from_millis(u64::from(HANDOFF_TIMEOUT_MS));
    let legacy_setup_possible = loop {
        match unsafe { WaitForSingleObject(*mutex, 200) } {
            // v1.2와 v1.3은 초기 설정 중에 뮤텍스를 잠그지 않고 핸들만 보관
            WAIT_OBJECT_0 => break mutex_existed,
            WAIT_ABANDONED => break false,
            WAIT_TIMEOUT => {
                if let Some(prompt) = find_window_by_class(&names.first_run_window) {
                    show_existing_window(unsafe { GetLastActivePopup(prompt) });
                    return Ok(Startup::Handled);
                }
                if let Some(dialog) = find_handoff_dialog(&names.main_window) {
                    show_existing_window(dialog);
                    return Ok(Startup::Handled);
                }
                if Instant::now() >= deadline {
                    // 구판 초기 설정 창에는 설정 경로 표시가 없어 직접 활성화하지 않고 안내
                    if find_window_by_class(&names.main_window).is_none() {
                        return Ok(Startup::InProgress);
                    }
                    return Err(AppError::from(
                        "another app startup did not finish within 5 seconds",
                    ));
                }
            }
            _ => return Err(last_error("WaitForSingleObject (startup lock)")),
        }
    };
    StartupLease {
        mutex,
        owns_startup_lock: true,
        replacement: None,
    }
    .check_existing_instance(&names.main_window, legacy_setup_possible)
}

pub(super) fn first_release_running() -> bool {
    // v1.0.0은 설정 폴더가 달라도 같은 뮤텍스를 사용. 어느 폴더의 앱인지 구분할 수 없어 자동 종료 대상에서 제외
    unsafe {
        OpenMutexW(
            SYNCHRONIZATION_SYNCHRONIZE,
            false,
            w!(r"Local\UnfocusMute.SingleInstance"),
        )
        .map(|mutex| drop(Owned::new(mutex)))
        .is_ok()
    }
}

pub(super) fn should_hide_window(
    replacement_pending: bool,
    first_run: bool,
    forced_minimized: bool,
    start_minimized: bool,
) -> bool {
    !replacement_pending && !first_run && (forced_minimized || start_minimized)
}

pub(super) fn show_main_window(hwnd: HWND) {
    activate_window(hwnd, |hwnd| unsafe { ShowWindow(hwnd, SW_RESTORE) });
}

fn wait_for_exit(
    existing: &ExistingInstance,
    mut retry_quit: impl FnMut() -> bool,
) -> Result<bool> {
    let interval = Duration::from_millis(u64::from(HANDOFF_TIMEOUT_MS));
    let mut retry_at = Instant::now() + interval;
    let mut message = MSG::default();
    loop {
        let remaining = retry_at.saturating_duration_since(Instant::now());
        let wait = unsafe {
            MsgWaitForMultipleObjects(
                Some(&[existing.process.handle()]),
                false,
                remaining.as_millis() as u32 + 1,
                QS_ALLINPUT,
            )
        };
        if wait == WAIT_OBJECT_0 {
            return Ok(true);
        }
        if wait != WAIT_TIMEOUT && wait.0 != WAIT_OBJECT_0.0 + 1 {
            return Err(last_error("MsgWaitForMultipleObjects (previous instance)"));
        }
        while unsafe { PeekMessageW(&mut message, None, 0, 0, PM_REMOVE) }.as_bool() {
            if message.message == WM_QUIT {
                return Ok(false);
            }
            dispatch_message(&message);
        }
        if Instant::now() >= retry_at {
            // 대화상자가 열린 이전 버전은 종료 요청을 놓칠 수 있어 창이 응답하는 동안만 재시도
            if !retry_quit() {
                check_existing_window_response(existing)?;
            }
            retry_at = Instant::now() + interval;
        }
    }
}

fn existing_ui_allows_handoff(existing: &ExistingInstance) -> Result<bool> {
    if !unsafe { IsWindowEnabled(existing.hwnd).as_bool() } {
        return Ok(false);
    }

    let info =
        process::gui_thread_info(existing.thread_id).context("read existing window state")?;
    let blocked_modes = GUI_INMENUMODE | GUI_POPUPMENUMODE | GUI_SYSTEMMENUMODE;
    Ok(info.flags.0 & blocked_modes.0 == 0)
}

pub(super) fn show_existing_window(hwnd: HWND) {
    activate_window(hwnd, |hwnd| unsafe { ShowWindowAsync(hwnd, SW_RESTORE) });
}

fn activate_window(hwnd: HWND, restore: impl FnOnce(HWND) -> windows::core::BOOL) {
    let hwnd = active_window_to_show(hwnd);
    let _ = restore(hwnd);
    unsafe {
        let _ = SetForegroundWindow(hwnd);
    }
}

fn active_window_to_show(hwnd: HWND) -> HWND {
    unsafe {
        if !IsWindowEnabled(hwnd).as_bool() {
            let mut popup = GetLastActivePopup(hwnd);
            if !popup.is_invalid() && !IsWindowEnabled(popup).as_bool() {
                // 설정 위에 오류 창을 띄운 동안에는 설정 창도 입력을 받을 수 없음
                popup = GetWindow(popup, GW_ENABLEDPOPUP).unwrap_or(popup);
            }
            if IsWindowVisible(popup).as_bool() && IsWindowEnabled(popup).as_bool() {
                return popup;
            }
        }
    }
    hwnd
}

fn find_window_by_class(class_name: &[u16]) -> Option<HWND> {
    unsafe { FindWindowW(PCWSTR(class_name.as_ptr()), PCWSTR::null()) }.ok()
}

fn find_handoff_dialog(class: &[u16]) -> Option<HWND> {
    let mut previous = None;
    // 인계 중에는 숨은 새 창과 종료 경고를 띄운 이전 창이 같은 클래스를 사용
    while let Ok(hwnd) =
        unsafe { FindWindowExW(None, previous, PCWSTR(class.as_ptr()), PCWSTR::null()) }
    {
        let popup = active_window_to_show(hwnd);
        if popup != hwnd {
            return Some(popup);
        }
        previous = Some(hwnd);
    }
    None
}

fn fnv1a(bytes: impl Iterator<Item = u8>) -> u64 {
    bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

// 구판과 같은 창과 잠금을 찾으려면 설정 경로를 UTF-16 LE 바이트로 해시해야 함
fn hash_path(path: &Path) -> u64 {
    fnv1a(path.as_os_str().encode_wide().flat_map(u16::to_le_bytes))
}

#[cfg(test)]
mod tests;
