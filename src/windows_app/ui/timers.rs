use super::AppWindow;
use super::constants::{
    AUDIO_FALLBACK_TIMER_ID, CONFIG_RELOAD_TIMER_ID, CONFIG_RELOAD_TIMER_INTERVAL_MS,
};
use super::state::StatusIssue;
use windows::Win32::Foundation::GetLastError;
use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum TimerUpdate {
    RestartAll,
    RetryMissing,
    SyncAudio,
    RestartAudio,
}

impl AppWindow {
    pub(super) fn desired_audio_interval(&self) -> Option<u32> {
        self.runtime
            .audio_poll_interval(self.monitors_targets(), self.config.polling_interval_ms)
    }

    pub(super) fn timer_tick(&mut self, timer_id: usize) {
        if !self.runtime.is_running() {
            return;
        }
        self.update_timers(TimerUpdate::RetryMissing);
        match timer_id {
            CONFIG_RELOAD_TIMER_ID => {
                // 새 자동 실행 설정을 같은 주기에 두 번 적용하지 않도록 이번 조회 전에 실패한 설정만 재시도
                let startup_retry = self.config_store.startup_attempts_left;
                let waiting = self.config_store.awaiting_initial_load;
                let config_requires_audio_update = self.reload_config_if_due();
                self.retry_pending_config_save();
                if let Some((setting, 1..)) = startup_retry
                    && self.sync_committed_startup(Some(setting))
                {
                    self.update_status();
                }
                self.retry_audio_search();
                self.process_monitor_changes(
                    config_requires_audio_update
                        || (waiting && !self.config_store.awaiting_initial_load),
                );
            }
            AUDIO_FALLBACK_TIMER_ID => {
                self.runtime.clear_foreground_process_name();
                self.runtime.managed_mute_foreground_retry_pending = false;
                self.tick();
            }
            _ => {}
        }
    }

    pub(super) fn update_timers(&mut self, update: TimerUpdate) {
        let retry = update == TimerUpdate::RetryMissing;
        let set_config =
            update == TimerUpdate::RestartAll || (retry && !self.runtime.config_reload_timer_ready);
        if set_config {
            self.runtime.config_reload_timer_ready =
                self.set_timer(CONFIG_RELOAD_TIMER_ID, CONFIG_RELOAD_TIMER_INTERVAL_MS);
        }
        let desired = self.desired_audio_interval();
        let audio_changed = desired != self.runtime.audio_fallback_timer_interval_ms;
        if retry && !set_config && !audio_changed {
            return;
        }
        if audio_changed || matches!(update, TimerUpdate::RestartAll | TimerUpdate::RestartAudio) {
            match desired {
                Some(interval) if self.set_timer(AUDIO_FALLBACK_TIMER_ID, interval) => {
                    self.runtime.audio_fallback_timer_interval_ms = desired;
                }
                None => self.clear_audio_fallback_timer(),
                _ => {}
            }
        }
        if self.runtime.config_reload_timer_ready
            && desired == self.runtime.audio_fallback_timer_interval_ms
        {
            self.clear_issue(StatusIssue::TimerSetupFailed);
        } else {
            self.set_issue(StatusIssue::TimerSetupFailed);
        }
    }

    pub(super) fn clear_timers(&mut self) {
        self.clear_timer(CONFIG_RELOAD_TIMER_ID);
        self.runtime.config_reload_timer_ready = false;
        self.clear_audio_fallback_timer();
    }

    fn clear_audio_fallback_timer(&mut self) {
        if self
            .runtime
            .audio_fallback_timer_interval_ms
            .take()
            .is_some()
        {
            self.clear_timer(AUDIO_FALLBACK_TIMER_ID);
        }
    }

    fn set_timer(&mut self, timer_id: usize, interval_ms: u32) -> bool {
        if (unsafe { SetTimer(Some(self.hwnd), timer_id, interval_ms, None) }) != 0 {
            return true;
        }

        let error = unsafe { GetLastError() }.0;
        let timer = if timer_id == CONFIG_RELOAD_TIMER_ID {
            "settings reload"
        } else {
            "audio polling"
        };
        self.issues.record_detail(
            StatusIssue::TimerSetupFailed,
            format!("SetTimer ({timer}, {interval_ms} ms) failed with Win32 error {error}"),
        );

        false
    }

    fn clear_timer(&self, timer_id: usize) {
        unsafe {
            let _ = KillTimer(Some(self.hwnd), timer_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::fixtures::config;
    use crate::windows_app::ui::runtime_state::RuntimeCoordinator;

    #[test]
    fn polling_stops_when_idle_and_shortens_only_for_a_pending_restore() {
        let mut config = config(&["game.exe"]);
        for (monitoring, managed, retry, interval, expected) in [
            (false, false, true, 3_000, None),
            (true, false, true, 3_000, Some(3_000)),
            (false, true, false, 3_000, Some(3_000)),
            (false, true, true, 3_000, Some(300)),
            (true, true, true, 100, Some(100)),
        ] {
            config.targets_mut()[0].managed_muted = managed;
            let mut runtime = RuntimeCoordinator::new(None, &config);
            runtime.managed_mute_foreground_retry_pending = retry;
            assert_eq!(runtime.audio_poll_interval(monitoring, interval), expected);
        }
    }
}
