use super::foreground::{ForegroundChanges, ForegroundEventHook};
use crate::config::AppConfig;
use crate::engine::{Foreground, MutePlanner, TargetRules};
use crate::windows_app::audio::{self, AudioController, LiveMutes, MuteRecovery};
use crate::windows_app::process::{ProcessNameResolver, foreground_pid};
use std::rc::Rc;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

const RETRY_FOREGROUND_MS: u32 = 300;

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

pub(super) enum Scan {
    Monitor,
    Restore,
}

#[derive(Default)]
pub(super) struct Monitor {
    pub(super) rules: TargetRules,
    pub(super) audio: Option<AudioController>,
    pub(super) foreground_hook: Option<ForegroundEventHook>,
    session_names: ProcessNameResolver,
    pub(super) foreground: ForegroundCache,
    pub(super) live: Rc<LiveMutes>,
    pub(super) recovery: MuteRecovery,
    pub(super) paused: bool,
    pub(super) phase: MonitorPhase,
    pub(super) reload_timer_active: bool,
    pub(super) poll_interval_ms: Option<u32>,
    pub(super) retry_foreground: bool,
}

impl Monitor {
    pub(super) fn new(previous: Option<HWND>, config: &AppConfig) -> Self {
        let recovery = MuteRecovery::new(config);
        Self {
            phase: previous.map_or(MonitorPhase::Active, |previous| {
                MonitorPhase::WaitingForHandoff {
                    previous,
                    legacy_pause: None,
                }
            }),
            retry_foreground: !recovery.is_empty(),
            rules: TargetRules::new(&config.targets),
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
        self.retry_foreground = false;
    }

    pub(super) fn has_managed_mutes(&self) -> bool {
        !self.live.is_empty() || !self.recovery.is_empty()
    }

    pub(super) fn audio_poll_interval(&self, monitoring: bool, interval_ms: u64) -> Option<u32> {
        let managed = self.has_managed_mutes();
        let interval = interval_ms as u32;
        if managed && self.retry_foreground {
            Some(interval.min(RETRY_FOREGROUND_MS))
        } else {
            (monitoring || managed).then_some(interval)
        }
    }

    pub(super) fn scan(
        &mut self,
        config: &AppConfig,
        ready: bool,
        changes: ForegroundChanges,
        mode: Scan,
    ) -> Option<String> {
        let (targets, pid, earlier) = match mode {
            Scan::Monitor => {
                if !changes.is_empty() {
                    self.foreground.clear();
                }
                let (pid, earlier) =
                    changes.finish(unsafe { GetForegroundWindow() }, foreground_pid);
                (&self.rules, pid, earlier)
            }
            Scan::Restore => (
                <&TargetRules>::default(),
                None,
                changes.observed_for_restore(),
            ),
        };
        let exiting = !self.active();
        // PID가 재사용될 수 있어 세션 이름은 매번 새로 조회하고 전면 창 이름만 유지
        let names = &mut self.session_names;
        self.recovery
            .observe_intermediate_foregrounds(&earlier, names);
        let foreground = if targets.is_empty() {
            Foreground::default()
        } else {
            self.foreground.resolve(pid, |pid| {
                names
                    .name(pid)
                    .map(str::to_owned)
                    .or_else(|| self.live.process_name(pid))
            })
        };
        let planner = MutePlanner {
            targets,
            registrations: &config.targets,
            foreground,
        };
        let detail = audio::apply_mute_plan(
            self.audio.as_ref().filter(|_| ready),
            names,
            &planner,
            &self.live,
            &mut self.recovery,
            exiting,
        );
        names.clear();
        detail
    }
}

#[derive(Default)]
pub(super) struct ForegroundCache(Option<(u32, String)>);

impl ForegroundCache {
    pub(super) fn clear(&mut self) {
        self.0 = None;
    }

    fn resolve(
        &mut self,
        pid: Option<u32>,
        lookup: impl FnOnce(u32) -> Option<String>,
    ) -> Foreground<'_> {
        if self.0.as_ref().map(|p| p.0) != pid {
            self.0 = pid.and_then(|p| Some((p, lookup(p)?)));
        }
        Foreground {
            pid,
            name: self.0.as_ref().map(|(_, name)| name.as_str()),
        }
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
        let runtime = Monitor::new(None, &config);
        assert!(runtime.retry_foreground);
    }

    #[test]
    fn foreground_name_cache_retries_misses_and_reuses_only_the_current_pid() {
        let mut cache = ForegroundCache::default();
        cache.resolve(Some(42), |_| Some("game.exe".into()));
        cache.resolve(Some(42), |_| unreachable!());
        cache.resolve(Some(43), |_| None);
        assert!(cache.0.is_none());
        cache.resolve(Some(43), |_| Some("chat.exe".into()));
        assert_eq!(cache.0, Some((43, "chat.exe".into())));
        cache.resolve(None, |_| unreachable!());
        assert!(cache.0.is_none());
    }
}
