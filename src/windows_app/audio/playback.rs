use super::live::OwnedSession;
use super::recovery::MuteRecovery;
use super::session::{SessionControl, VolumeReading};
use crate::config::{TargetLookup, TargetProcess};
use crate::engine::{Foreground, MutePlanner};
use crate::windows_app::process::ProcessNameResolver;

mod game;
use game::{GamePlayback, PlaybackPhase};

#[derive(Default)]
pub(super) struct BackgroundMutes(Vec<GamePlayback>);

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum PlaybackMode {
    Foreground,
    Background,
    UnknownFocus,
    Restore,
}

#[derive(Clone, Copy)]
pub(super) enum RestoreBlock {
    MissingId,
    MuteRead(windows::core::HRESULT),
}

impl RestoreBlock {
    pub(super) fn detail(self) -> String {
        let why = "restore deferred: GetSessionInstanceIdentifier unavailable";
        match self {
            Self::MissingId => format!("{why}, possible manual mute"),
            Self::MuteRead(code) => {
                format!("{why}, previous GetMute failed (HRESULT 0x{:08X})", code.0)
            }
        }
    }
}

impl MutePlanner<'_> {
    pub(super) fn playback_mode(&self, name: &str, pid: u32) -> PlaybackMode {
        if !self.targets.matches(name, pid) {
            PlaybackMode::Restore
        } else if self.foreground.matches(name, pid) {
            PlaybackMode::Foreground
        } else if self.foreground.name.is_some() {
            PlaybackMode::Background
        } else {
            PlaybackMode::UnknownFocus
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PlaybackRestore {
    Restored,
    AlreadyAudible,
    Pending,
    Unavailable,
}

type RestoreStream<'a> =
    dyn FnMut(&str, &str, &SessionControl, bool, Option<VolumeReading>) -> PlaybackRestore + 'a;

impl MuteRecovery {
    pub(crate) fn observe_intermediate_foregrounds(
        &mut self,
        pids: &[u32],
        names: &mut ProcessNameResolver,
    ) {
        for &pid in pids {
            if !self
                .background
                .0
                .iter()
                .any(|g| g.phase != PlaybackPhase::Observing)
            {
                break;
            }
            let name = names.name(pid);
            let foreground = Foreground {
                pid: Some(pid),
                name,
            };
            self.background
                .0
                .retain_mut(|game| game.advance_focus(foreground, false));
        }
    }
}

impl BackgroundMutes {
    fn index(&self, name: &str, pid: u32) -> Option<usize> {
        self.0.iter().position(|g| g.pid == pid && g.name == name)
    }

    pub(super) fn find_game(&mut self, name: &str, pid: u32) -> Option<&mut GamePlayback> {
        let i = self.index(name, pid)?;
        Some(&mut self.0[i])
    }

    pub(super) fn track_game(&mut self, name: &str, pid: u32) -> &mut GamePlayback {
        match self.index(name, pid) {
            Some(i) => &mut self.0[i],
            None => self.0.push_mut(GamePlayback::new(name, pid)),
        }
    }

    pub(super) fn retain_registrations(&mut self, targets: &[TargetProcess]) {
        self.0.retain_mut(|game| {
            let rules = targets.session_targets(&game.name, game.pid);
            rules != [None, None]
                && (rules.into_iter().flatten().any(|i| targets[i].enabled)
                    || game.keep_independent_streams())
        });
    }

    pub(super) fn stop_waiting(&mut self) {
        self.0.retain_mut(GamePlayback::keep_independent_streams);
    }

    pub(super) fn finish_foreground_return(&mut self) {
        self.0.retain_mut(|game| {
            game.phase == PlaybackPhase::Background || game.keep_independent_streams()
        });
    }

    pub(super) fn keep_paused_registrations(
        &mut self,
        mut stopped: Self,
        targets: &[TargetProcess],
    ) {
        stopped.retain_registrations(targets);
        self.0.append(&mut stopped.0);
    }

    pub(super) fn take_where(&mut self, release: impl Fn(&str, u32) -> bool) -> Self {
        Self(self.0.extract_if(.., |g| release(&g.name, g.pid)).collect())
    }

    pub(super) fn pending(&self) -> impl Iterator<Item = (&str, u32)> {
        self.0
            .iter()
            .filter(|g| g.phase.awaits_restore())
            .map(|g| (g.name.as_str(), g.pid))
    }

    pub(super) fn armed(&self) -> bool {
        self.pending().next().is_some()
    }

    pub(super) fn process_name(&self, pid: u32) -> Option<&str> {
        self.0.iter().find_map(|g| g.process_name(pid))
    }

    pub(super) fn begin_scan(
        &mut self,
        planner: &MutePlanner<'_>,
        lost_output: impl Fn(&str, u64) -> bool,
        retry: &mut Vec<(String, Option<u32>)>,
    ) {
        for ended in self
            .0
            .extract_if(.., |game| !game.begin_scan(planner, &lost_output))
        {
            if ended.restore_failed {
                retry.push((ended.name, None));
            }
        }
    }

    pub(super) fn defer_failed_unmute(&mut self, session: &OwnedSession) -> bool {
        if let Some(game) = self.find_game(&session.name, session.record.control.pid)
            && game.phase.awaits_restore()
        {
            game.restore_failed = true;
            return true;
        }
        false
    }

    pub(super) fn record_mute_state(&mut self, session: &OwnedSession, muted: bool) {
        let pid = session.record.control.pid;
        let game = if muted {
            Some(self.track_game(&session.name, pid))
        } else {
            self.find_game(&session.name, pid)
        };
        if let Some(game) = game {
            game.record_mute_state(session, muted);
        }
    }

    pub(super) fn mark_unverified_outputs(&mut self, unverified: impl Fn(&str) -> bool) {
        for game in &mut self.0 {
            game.mark_unverified_outputs(&unverified);
        }
    }

    pub(super) fn finish_scan(
        &mut self,
        planner: &MutePlanner<'_>,
        final_inventory: bool,
        retry: &mut Vec<(String, Option<u32>)>,
        mut matches_name: impl FnMut(u32, &str) -> Option<bool>,
        restore: &mut RestoreStream<'_>,
    ) -> Option<RestoreBlock> {
        let mut failure = None;
        self.0.retain_mut(|game| {
            let mut unreadable = false;
            let result = game.finish_scan(planner, &mut |name, output, control, known, reading| {
                let result = restore(name, output, control, known, reading);
                unreadable |= result == PlaybackRestore::Unavailable;
                result
            });
            let keep = match result {
                Ok(keep) => keep,
                Err(detail) => {
                    failure.get_or_insert(detail);
                    return true;
                }
            };
            if keep && final_inventory && !unreadable && game.restore_failed {
                let running = game.process.as_ref().map_or_else(
                    || matches_name(game.pid, &game.name) == Some(true),
                    |p| p.is_running(),
                );
                retry.push((game.name.clone(), running.then_some(game.pid)));
            }
            keep && (!final_inventory || unreadable)
        });
        failure
    }
}
