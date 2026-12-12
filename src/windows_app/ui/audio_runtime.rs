use super::AppWindow;
use super::constants::WM_MONITOR_CHANGED;
use super::foreground::ForegroundEventHook;
use super::state::StatusIssue;
use super::timers::TimerUpdate;
use crate::config::{TargetProcess, stopped_targets};
use crate::windows_app::audio::AudioController;
use crate::windows_app::error::Result;
use crate::windows_app::process;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

pub(super) fn refresh_audio_controller(
    slot: &mut Option<AudioController>,
    hwnd: HWND,
) -> Result<&AudioController> {
    let audio = match slot {
        Some(audio) => {
            audio.refresh_endpoints()?;
            audio
        }
        None => {
            let window = hwnd.0 as usize;
            let audio = AudioController::new(move || {
                super::win32::post(HWND(window as _), WM_MONITOR_CHANGED).is_ok()
            })?;
            slot.insert(audio)
        }
    };
    // 출력 장치가 하나도 없어도 첫 장치 연결 알림을 받으려면 컨트롤러가 필요
    Ok(audio)
}

impl AppWindow {
    fn take_audio_notification(&mut self) -> bool {
        let Some(audio) = self
            .runtime
            .audio
            .as_ref()
            .filter(|audio| audio.take_notification())
        else {
            return false;
        };
        if !self.monitoring_needs_audio() {
            audio.prune_announcements();
        }
        self.search.invalidate_audio_sessions();
        self.refresh_focused_audio_search();
        true
    }

    pub(super) fn process_monitor_changes(&mut self, config_requires_audio_update: bool) {
        let audio_changed = self.take_audio_notification();
        if !self.runtime.is_running() {
            return;
        }
        if ForegroundEventHook::has_pending()
            || config_requires_audio_update
            || (audio_changed && self.monitoring_needs_audio())
        {
            self.tick();
        }
    }

    pub(super) fn tick(&mut self) {
        if !self.runtime.is_running() {
            return;
        }
        self.take_audio_notification();
        self.reload_config_if_due();

        if !self.monitors_targets() {
            self.clear_issue(StatusIssue::ForegroundHookUnavailable);
            // 마지막 항목을 중지한 직후에도 해제된 음소거 기록은 설정에 반영
            let _ = self.restore_managed_mutes();
        } else {
            self.ensure_foreground_hook();
            self.update_timers(TimerUpdate::SyncAudio);
            let scan_endpoints = self.ensure_audio_controller();
            let changes = ForegroundEventHook::take_pending();
            let changed = !changes.is_empty();
            if changed {
                self.runtime.clear_foreground_process_name();
            }
            let (pid, earlier) =
                changes.finish(unsafe { GetForegroundWindow() }, process::foreground_pid);
            let detail = self.runtime.apply_mute_plan(
                scan_endpoints,
                &self.target_rules,
                &self.config.targets,
                pid,
                &earlier,
            );
            self.finish_mute_plan(detail);
            if changed {
                self.runtime.managed_mute_foreground_retry_pending =
                    self.runtime.has_managed_mutes();
                self.update_timers(TimerUpdate::RestartAudio);
            }
        }
        self.release_idle_audio();
        self.update_timers(TimerUpdate::SyncAudio);
        self.update_status();
    }

    pub(super) fn restore_managed_mutes(&mut self) -> Option<StatusIssue> {
        if self.runtime.recovery.is_empty() || !self.runtime.active() {
            self.runtime.live.release_all();
        }
        let restoring = self.runtime.has_managed_mutes();
        let scan_endpoints = restoring && self.ensure_audio_controller();
        let changes = ForegroundEventHook::take_pending();
        self.runtime.foreground_hook = None;
        let detail = if restoring {
            let earlier = changes.observed_for_restore();
            self.runtime
                .apply_mute_plan(
                    scan_endpoints,
                    Default::default(),
                    &self.config.targets,
                    None,
                    &earlier,
                )
                .or_else(|| self.runtime.recovery.pending_detail())
        } else {
            None
        };
        if self.runtime.paused {
            self.runtime.recovery.finish_pause(&self.runtime.live);
        }
        let pending = self.runtime.has_managed_mutes();
        let issue = self.finish_mute_plan(if pending { detail } else { None });
        if pending && self.issues.contains(StatusIssue::AudioUnavailable) {
            Some(StatusIssue::AudioUnavailable)
        } else {
            issue
        }
    }

    fn finish_mute_plan(&mut self, detail: Option<String>) -> Option<StatusIssue> {
        let markers_changed = self
            .runtime
            .recovery
            .update_markers(&self.runtime.live, &mut self.config);
        if markers_changed {
            self.save_runtime_mute_state();
        }
        self.runtime.managed_mute_foreground_retry_pending &= self.runtime.has_managed_mutes();
        let issue = self.report_issue(StatusIssue::AudioUpdateFailed, detail);
        self.refresh_live_mute_display();
        issue
    }

    pub(super) fn restore_stopped_targets(&mut self, previous: &[TargetProcess]) {
        if !self.runtime.has_managed_mutes() {
            return;
        }
        let (removed, paused) = stopped_targets(previous, &self.config.targets);
        if paused.is_empty() && removed.is_empty() {
            return;
        }
        // 계속 감시할 앱도 같은 창 전환을 처리해야 하므로 대기 중인 알림은 그대로 둠
        let observed = ForegroundEventHook::pending().observed_for_restore();
        for (targets, pause) in [(&removed, false), (&paused, true)] {
            if targets.is_empty() {
                continue;
            }
            let detail = self.runtime.recovery.release_targets(
                &self.runtime.live,
                targets,
                &self.config.targets,
                pause,
                &observed,
                || refresh_audio_controller(&mut self.runtime.audio, self.hwnd),
            );
            if !pause && let Some(detail) = detail {
                self.set_issue_with_detail(StatusIssue::MuteRestoreIncomplete, detail);
            }
        }
    }

    fn ensure_audio_controller(&mut self) -> bool {
        let detail = refresh_audio_controller(&mut self.runtime.audio, self.hwnd).err();
        self.report_issue(StatusIssue::AudioUnavailable, detail)
            .is_none()
    }

    pub(super) fn monitors_targets(&self) -> bool {
        !self.runtime.paused
            && !self.config_store.awaiting_initial_load
            && !self.target_rules.is_empty()
    }

    pub(super) fn monitoring_needs_audio(&self) -> bool {
        self.desired_audio_interval().is_some()
    }

    pub(super) fn release_idle_audio(&mut self) {
        if self.monitoring_needs_audio() {
            return;
        }
        self.runtime.audio = None;
        self.search.invalidate_audio_sessions();
        self.clear_issues(
            StatusIssue::AudioUnavailable.bit() | StatusIssue::AudioUpdateFailed.bit(),
        );
    }

    fn ensure_foreground_hook(&mut self) {
        if self.runtime.foreground_hook.is_some() {
            return;
        }
        match unsafe { ForegroundEventHook::new(self.hwnd) } {
            Ok(hook) => {
                self.runtime.foreground_hook = Some(hook);
                self.clear_issue(StatusIssue::ForegroundHookUnavailable);
            }
            Err(error) => self.set_issue_with_detail(StatusIssue::ForegroundHookUnavailable, error),
        }
    }

    pub(super) fn toggle_pause(&mut self) {
        self.runtime.paused = !self.runtime.paused;
        self.tick();
    }
}
