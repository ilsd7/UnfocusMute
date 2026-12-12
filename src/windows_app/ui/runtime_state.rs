use super::ForegroundEventHook;
use crate::config::{AppConfig, TargetProcess};
use crate::engine::{Foreground, MutePlanner, TargetRules};
use crate::windows_app::audio::{self, AudioController, LiveMutes, MuteRecovery};
use crate::windows_app::process::ProcessNameResolver;
use std::rc::Rc;
use windows::Win32::Foundation::HWND;

const MANAGED_MUTE_FOREGROUND_RETRY_INTERVAL_MS: u32 = 300;

#[derive(Default)]
pub(super) enum MonitorPhase {
    WaitingForHandoff {
        previous: HWND,
        legacy_pause: Option<bool>,
    },
    Active,
    #[default]
    Stopped,
}

#[derive(Default)]
pub(super) struct RuntimeCoordinator {
    pub(super) audio: Option<AudioController>,
    pub(super) foreground_hook: Option<ForegroundEventHook>,
    foreground_name_cache: Option<(u32, String)>,
    pub(super) live: Rc<LiveMutes>,
    pub(super) recovery: MuteRecovery,
    pub(super) paused: bool,
    pub(super) phase: MonitorPhase,
    pub(super) config_reload_timer_ready: bool,
    pub(super) audio_fallback_timer_interval_ms: Option<u32>,
    pub(super) managed_mute_foreground_retry_pending: bool,
}

impl RuntimeCoordinator {
    pub(super) fn new(previous: Option<HWND>, config: &AppConfig) -> Self {
        let recovery = MuteRecovery::new(config);
        Self {
            phase: previous.map_or(MonitorPhase::Active, |previous| {
                MonitorPhase::WaitingForHandoff {
                    previous,
                    legacy_pause: None,
                }
            }),
            managed_mute_foreground_retry_pending: !recovery.is_empty(),
            recovery,
            ..Default::default()
        }
    }

    pub(super) fn is_running(&self) -> bool {
        self.active() && !self.live.ending()
    }

    pub(super) fn active(&self) -> bool {
        matches!(self.phase, MonitorPhase::Active)
    }

    pub(super) fn waiting_for_handoff(&self) -> bool {
        matches!(self.phase, MonitorPhase::WaitingForHandoff { .. })
    }

    pub(super) fn deactivate(&mut self) {
        if self.active() {
            self.phase = MonitorPhase::Stopped;
        }
        self.managed_mute_foreground_retry_pending = false;
    }

    pub(super) fn has_managed_mutes(&self) -> bool {
        !self.live.is_empty() || !self.recovery.is_empty()
    }

    pub(super) fn audio_poll_interval(&self, monitoring: bool, interval_ms: u64) -> Option<u32> {
        let managed = self.has_managed_mutes();
        let interval = interval_ms as u32;
        if managed && self.managed_mute_foreground_retry_pending {
            Some(interval.min(MANAGED_MUTE_FOREGROUND_RETRY_INTERVAL_MS))
        } else {
            (monitoring || managed).then_some(interval)
        }
    }

    pub(super) fn apply_mute_plan(
        &mut self,
        scan_endpoints: bool,
        targets: &TargetRules,
        registrations: &[TargetProcess],
        foreground: Option<u32>,
        previous_foregrounds: &[u32],
    ) -> Option<String> {
        // PID가 재사용될 수 있어 세션의 실행 파일명을 확인할 때는 전면 프로세스의 이름 캐시를 쓰지 않음
        let mut process_names = ProcessNameResolver::default();
        self.recovery
            .observe_intermediate_foregrounds(previous_foregrounds, &mut process_names);
        if !targets.is_empty() {
            self.update_foreground_process_name(foreground, |pid| {
                process_names.name(pid).map(str::to_owned)
            });
        }
        let name = self
            .foreground_name_cache
            .as_ref()
            .filter(|(pid, _)| Some(*pid) == foreground)
            .map(|(_, name)| name.as_str());
        let planner = MutePlanner {
            targets,
            registrations,
            foreground: Foreground {
                pid: foreground,
                name,
            },
        };
        let exiting = !self.active();
        audio::apply_mute_plan(
            self.audio.as_ref().filter(|_| scan_endpoints),
            process_names,
            &planner,
            &self.live,
            &mut self.recovery,
            exiting,
        )
    }

    fn update_foreground_process_name(
        &mut self,
        foreground_pid: Option<u32>,
        lookup: impl FnOnce(u32) -> Option<String>,
    ) {
        let cached_pid = self.foreground_name_cache.as_ref().map(|(pid, _)| *pid);
        if cached_pid != foreground_pid {
            self.foreground_name_cache = foreground_pid.and_then(|pid| {
                lookup(pid)
                    .or_else(|| self.live.process_name(pid))
                    .map(|name| (pid, name))
            });
        }
    }

    pub(super) fn clear_foreground_process_name(&mut self) {
        self.foreground_name_cache = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn marked_registrations_request_a_startup_retry() {
        let mut config = AppConfig::default();
        config.add_target("game.exe");
        config.targets_mut()[0].managed_muted = true;
        let runtime = RuntimeCoordinator::new(None, &config);
        assert!(runtime.managed_mute_foreground_retry_pending);
    }

    #[test]
    fn foreground_name_cache_retries_misses_and_reuses_only_the_current_pid() {
        let mut runtime = RuntimeCoordinator::default();
        runtime.update_foreground_process_name(Some(42), |_| Some("game.exe".into()));
        runtime.update_foreground_process_name(Some(42), |_| unreachable!());
        runtime.update_foreground_process_name(Some(43), |_| None);
        assert!(runtime.foreground_name_cache.is_none());
        runtime.update_foreground_process_name(Some(43), |_| Some("chat.exe".into()));
        assert_eq!(runtime.foreground_name_cache, Some((43, "chat.exe".into())));
        runtime.update_foreground_process_name(None, |_| unreachable!());
        assert!(runtime.foreground_name_cache.is_none());
    }
}
