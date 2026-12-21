use super::super::prelude::*;
use super::super::{AppWindow, runtime_state::MonitorPhase};
use super::{ExistingInstance, HANDOFF_TIMEOUT_MS};
use crate::windows_app::process;
use std::cmp::Ordering;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;

const MONITOR_RUNNING: usize = 0x554d01;
const MONITOR_PAUSED: usize = 0x554d02;
const LEGACY_COPYDATA_ID: usize = 0x5546_4d48;
pub(super) type ReleaseVersion = (u32, u32, u32);

pub(in super::super) const HANDOFF_REJECTED: LRESULT = LRESULT(-1);

impl AppWindow {
    // 구판이 직접 음소거를 풀도록 WM_COPYDATA의 세션 인계는 거절하고 일시 중지 여부만 읽음
    pub(in super::super) unsafe fn receive_legacy_pause(&mut self, previous: HWND, lparam: LPARAM) {
        if let MonitorPhase::WaitingForHandoff {
            previous: expected,
            legacy_pause,
        } = &mut self.runtime.phase
            && *expected == previous
            && let Some(data) = unsafe { (lparam.0 as *const COPYDATASTRUCT).as_ref() }
            && data.dwData == LEGACY_COPYDATA_ID
            && (1..=1024 * 1024).contains(&data.cbData)
            && !data.lpData.is_null()
        {
            let bytes = unsafe {
                std::slice::from_raw_parts(data.lpData.cast::<u8>(), data.cbData as usize)
            };
            *legacy_pause = crate::config::AppConfig::legacy_pause(bytes);
        }
    }

    pub(in super::super) fn handoff_state(&mut self, successor: HWND) -> LRESULT {
        if !self.runtime.active()
            || !handoff_successor_is_valid(successor)
            || !self.retry_pending_config_save()
        {
            HANDOFF_REJECTED
        } else if self.runtime.paused {
            LRESULT(MONITOR_PAUSED as isize)
        } else {
            LRESULT(MONITOR_RUNNING as isize)
        }
    }
}

pub(super) fn handoff_version(process_id: u32, order: Ordering) -> Option<ReleaseVersion> {
    let version = version_from_executable_name(&process::process_name(process_id)?)?;
    let current = parse_release_version(env!("CARGO_PKG_VERSION"))?;
    (version.cmp(&current) == order).then_some(version)
}

fn version_from_executable_name(normalized_name: &str) -> Option<ReleaseVersion> {
    let version = normalized_name
        .strip_prefix("unfocusmute-v")?
        .strip_suffix(".exe")?;
    parse_release_version(version)
}

fn parse_release_version(version: &str) -> Option<ReleaseVersion> {
    let mut parts = version.split('.');
    let parsed = (
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
        parts.next()?.parse().ok()?,
    );
    parts.next().is_none().then_some(parsed)
}

pub(super) fn monitor_pause(
    version: ReleaseVersion,
    reply: Option<usize>,
    legacy_pause: Option<bool>,
) -> Option<bool> {
    match reply {
        Some(MONITOR_RUNNING) => Some(false),
        Some(MONITOR_PAUSED) => Some(true),
        // v1.5.0부터는 실패해도 0을 반환하므로 그 이전 버전에서만 0을 모니터링 중으로 해석
        Some(0) if version < (1, 5, 0) => Some(false),
        _ => legacy_pause,
    }
}

pub(in super::super) fn request_monitor_state(previous: HWND, successor: HWND) -> Option<usize> {
    send_with_timeout(
        previous,
        WM_REQUEST_HANDOFF_STATE,
        WPARAM(successor.0 as usize),
        SMTO_ERRORONEXIT,
    )
}

fn send_with_timeout(
    hwnd: HWND,
    message: u32,
    param: WPARAM,
    flags: SEND_MESSAGE_TIMEOUT_FLAGS,
) -> Option<usize> {
    let mut reply = 0;
    let sent = unsafe {
        SendMessageTimeoutW(
            hwnd,
            message,
            param,
            LPARAM(0),
            SMTO_ABORTIFHUNG | flags,
            HANDOFF_TIMEOUT_MS,
            Some(&mut reply),
        )
    };
    (sent.0 != 0).then_some(reply)
}

fn handoff_successor_is_valid(hwnd: HWND) -> bool {
    process::window_process(hwnd)
        .and_then(|(_, pid)| handoff_version(pid, Ordering::Greater))
        .is_some()
}

pub(super) fn check_existing_window_response(existing: &ExistingInstance) -> Result<()> {
    let responsive = existing.owns_window()
        && send_with_timeout(existing.hwnd, WM_NULL, WPARAM(0), SMTO_BLOCK).is_some();
    if responsive || existing.process.has_exited() {
        Ok(())
    } else {
        Err(AppError::from(
            "the running older version is not responding; close it, then start this version again",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versioned_executable_name_parses_release_version_case_insensitively() {
        for (file, version) in [
            ("UNFOCUSMUTE-v1.5.0.EXE", Some((1, 5, 0))),
            ("UnfocusMute.exe", None),
        ] {
            let name =
                crate::config::normalize_supported_process_name_utf16(&crate::wide::to_wide(file))
                    .unwrap();
            assert_eq!(version_from_executable_name(&name), version);
        }
        assert_eq!(parse_release_version("1.5.0.1"), None);
    }

    #[test]
    fn zero_reply_only_defaults_to_running_before_state_handoff_existed() {
        assert_eq!(monitor_pause((1, 3, 5), Some(0), None), Some(false));
        for version in [(1, 5, 0), (1, 6, 0)] {
            assert_eq!(monitor_pause(version, Some(0), None), None);
            for paused in [false, true] {
                assert_eq!(monitor_pause(version, Some(0), Some(paused)), Some(paused));
            }
        }
        let version = parse_release_version(env!("CARGO_PKG_VERSION")).unwrap();
        assert_eq!(
            monitor_pause(version, Some(MONITOR_RUNNING), None),
            Some(false)
        );
        assert_eq!(
            monitor_pause(version, Some(MONITOR_PAUSED), None),
            Some(true)
        );
        assert_eq!(monitor_pause(version, Some(usize::MAX), None), None);
    }

    #[test]
    fn legacy_handoff_waits_for_unsaved_mute_changes() {
        let dirty = br#"{"version":1,"paused":true,"sessions":[],"target_mute_states":[{"process_name":"game.exe","pid":null,"muted":false}]}"#;
        let saved = br#"{"version":1,"paused":true,"sessions":[]}"#;
        let handoff = |offer| {
            monitor_pause(
                (1, 5, 0),
                Some(0),
                crate::config::AppConfig::legacy_pause(offer),
            )
        };
        assert_eq!(handoff(dirty), None);
        assert_eq!(handoff(saved), Some(true));
    }
}
