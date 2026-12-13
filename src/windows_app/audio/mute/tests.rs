use super::*;
use crate::config::{AppConfig, TargetProcess};
use crate::engine::{Foreground, TargetRules};
use crate::windows_app::audio::test_session::{
    NamedSession, Outputs, disconnectable_session, session as audio_session,
};

use Mode::*;
use SessionVisit::ScannedOutput as Scanned;

fn unreadable(detail: &'static str) -> SessionVisit<'static> {
    SessionVisit::Unreadable(detail.into())
}

fn sessions<const N: usize>(specs: [(&'static str, bool); N]) -> [NamedSession; N] {
    specs.map(|(instance, muted)| audio_session(instance, muted))
}

fn playback_case<const N: usize>(specs: [(&'static str, bool); N]) -> (Monitor, [NamedSession; N]) {
    (Monitor::new(false), sessions(specs))
}

// 처음에 A만 재생 중이고 나머지는 음소거돼 있는 출력 전환 시나리오
fn switching<const N: usize>(
    muted: [&'static str; N],
) -> (Monitor, NamedSession, [NamedSession; N]) {
    let (app, [a]) = playback_case([("A", false)]);
    (app, a, muted.map(|id| audio_session(id, true)))
}

fn two_audible_sources<const N: usize>(
    muted: [&'static str; N],
) -> (Monitor, [NamedSession; 2], [NamedSession; N]) {
    let (app, sources) = playback_case([("A", false), ("B", false)]);
    (app, sources, muted.map(|id| audio_session(id, true)))
}

fn recovery_case<const N: usize>(specs: [(&'static str, bool); N]) -> (Monitor, [NamedSession; N]) {
    (Monitor::new(true), sessions(specs))
}

fn muted_recovery<const N: usize>(instances: [&'static str; N]) -> (Monitor, [NamedSession; N]) {
    recovery_case(instances.map(|instance| (instance, true)))
}

#[track_caller]
fn observe_muted_speakers(app: &mut Monitor, game: &NamedSession) {
    app.at_output(Background, "speakers", &[game]);
    assert!(game.muted());
}

#[track_caller]
fn expire_muted_speakers(app: &mut Monitor, game: &NamedSession) {
    observe_muted_speakers(app, game);
    game.expire();
}

struct Monitor {
    config: AppConfig,
    live: LiveMutes,
    recovery: MuteRecovery,
}

impl Monitor {
    fn new(marked: bool) -> Self {
        let mut config = AppConfig::default();
        config.add_target("game.exe");
        config.targets_mut()[0].managed_muted = marked;
        Self {
            recovery: MuteRecovery::new(&config),
            config,
            live: LiveMutes::default(),
        }
    }

    fn restart_recovery(&mut self) {
        self.recovery = MuteRecovery::new(&self.config);
    }

    fn use_game_pid(&mut self, pid: Option<u32>) {
        if let Some(pid) = pid {
            self.config.targets_mut().clear();
            self.config.add_pid_target("game.exe", pid);
        }
    }

    fn stop_target(&mut self, index: usize, remove: bool, source: Outputs<'_>) -> Option<String> {
        let target = self.stop_registration(index, remove);
        self.release_group(&[target], !remove, source)
    }

    fn release_group(
        &mut self,
        group: &[TargetProcess],
        pause: bool,
        source: Outputs<'_>,
    ) -> Option<String> {
        let detail = self.recovery.release_targets(
            &self.live,
            group,
            &self.config.targets,
            pause,
            &[],
            || Ok(source),
        );
        self.recovery.reload(&mut self.config, &self.live);
        detail
    }

    fn stop_all(&mut self, pause: bool, source: Outputs<'_>) -> Option<String> {
        let previous = self.config.targets.clone();
        if pause {
            for i in 0..previous.len() {
                self.config.set_target_enabled_at(i, false);
            }
        } else {
            self.config.targets_mut().clear();
        }
        let (removed, paused) = crate::config::stopped_targets(&previous, &self.config.targets);
        self.release_group(if pause { &paused } else { &removed }, pause, source)
    }

    fn stop_registration(&mut self, index: usize, remove: bool) -> TargetProcess {
        let target = self.config.targets[index].clone();
        if remove {
            self.config.remove_target_at(index);
        } else {
            self.config.set_target_enabled_at(index, false);
        }
        target
    }

    fn outputs(&mut self, mode: Mode, rows: &[(&str, &NamedSession)]) -> Option<String> {
        self.scan_source(mode, Outputs::named(rows))
    }

    #[track_caller]
    fn assert_manual_mute_on_resume(
        &mut self,
        rows: &[(&str, &NamedSession)],
        game: &NamedSession,
        manual: &NamedSession,
    ) {
        for (inactive, mode) in [(true, Background), (false, Foreground)] {
            manual.state.inactive.set(inactive);
            self.outputs(mode, rows);
            assert_eq!(game.muted(), inactive);
            assert!(manual.muted());
        }
    }

    fn on_outputs(
        &mut self,
        mode: Mode,
        active: &[&str],
        rows: &[(&str, &NamedSession)],
    ) -> Option<String> {
        self.scan_source(mode, Outputs::named(rows).with_devices(active))
    }

    fn foreground_on(&mut self, active: &[&str], rows: &[(&str, &NamedSession)]) -> Option<String> {
        self.on_outputs(Foreground, active, rows)
    }

    fn at_output(&mut self, mode: Mode, id: &str, sessions: &[&NamedSession]) -> Option<String> {
        self.scan_source(mode, Outputs::at(id, sessions))
    }

    fn on_device(&mut self, mode: Mode, id: &str, sessions: &[&NamedSession]) -> Option<String> {
        self.scan_source(mode, Outputs::at(id, sessions).with_devices(&[id]))
    }

    fn scan(&mut self, mode: Mode, sessions: &[&NamedSession]) -> Option<String> {
        self.at_output(mode, "test", sessions)
    }

    fn inventory(
        &mut self,
        mode: Mode,
        rows: &[(&str, SessionVisit<'static>)],
        error: Option<&'static str>,
    ) -> Option<String> {
        self.scan_source(mode, Outputs::new(rows.iter().cloned(), error))
    }

    fn scan_events(
        &mut self,
        mode: Mode,
        events: &[SessionVisit<'static>],
        error: Option<&'static str>,
    ) -> Option<String> {
        let events = events.iter().cloned().map(|event| ("test", event));
        self.scan_source(mode, Outputs::new(events, error))
    }

    fn scan_source(&mut self, mode: Mode, source: Outputs<'_>) -> Option<String> {
        self.recovery.sync_registrations(&self.config.targets);
        let targets = match mode {
            Paused | Exit => TargetRules::default(),
            _ => TargetRules::new(&self.config.targets),
        };
        let (foreground, name) = match mode {
            Foreground => (Some(std::process::id()), Some("game.exe")),
            Background => (Some(u32::MAX - 50), Some("other-window.exe")),
            _ => (None, None),
        };
        let planner = MutePlanner {
            targets: &targets,
            registrations: &self.config.targets,
            foreground: Foreground {
                pid: foreground,
                name,
            },
        };
        let detail = apply_mute_plan(
            Some(source),
            &mut ProcessNameResolver::default(),
            &planner,
            &self.live,
            &mut self.recovery,
            matches!(mode, Exit),
        );
        if matches!(mode, Paused) {
            self.recovery.finish_pause(&self.live);
        }
        self.recovery.update_markers(&self.live, &mut self.config);
        detail
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Foreground,
    Background,
    UnidentifiedForeground,
    Paused,
    Exit,
}

mod live_controls;
mod manual_mutes;
mod output_switches;
mod startup_recovery;
mod stopping;
