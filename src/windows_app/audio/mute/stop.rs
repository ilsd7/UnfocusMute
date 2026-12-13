use super::{LiveMutes, MutePlanner, MuteRecovery, OwnedSession, Scope, SessionSource};
use crate::config::{TargetLookup, TargetProcess};
use crate::windows_app::{error::Result, process::ProcessNameResolver};

impl MuteRecovery {
    pub(in crate::windows_app) fn release_targets<S: SessionSource>(
        &mut self,
        live: &LiveMutes,
        targets: &[TargetProcess],
        registrations: &[TargetProcess],
        paused: bool,
        observed_foregrounds: &[u32],
        refresh: impl FnOnce() -> Result<S>,
    ) -> Option<String> {
        let mut pairs = std::mem::take(&mut self.joint_pauses);
        if paused {
            pairs.extend(
                targets
                    .iter()
                    .filter(|t| t.pid.is_some() && targets.find_target((&t.name, None)).is_some())
                    .map(TargetProcess::owned_identity),
            );
        }
        let owners = |name: &str, pid| {
            let shared = pairs.iter().any(|id| id.key() == (name, Some(pid)));
            registrations.recovery_targets(name, Some(pid), shared)
        };
        let exclusive = |name: &str, pid| {
            targets.session_targets(name, pid) != [None; 2]
                && !owners(name, pid)
                    .into_iter()
                    .flatten()
                    .any(|t| !paused || t.enabled)
        };
        let exclusive_session = |s: &OwnedSession| exclusive(&s.owner.name, s.record.control.pid);
        let mut stopped = self.take_targets(targets, exclusive);
        let mut names = ProcessNameResolver::default();
        let (remaining, direct_error) = live.release_sessions(exclusive_session, |s| {
            if !s.ended() {
                stopped.background.record_mute_state(s, false);
            }
        });
        stopped.observe_intermediate_foregrounds(observed_foregrounds, &mut names);
        if !paused {
            stopped.background.finish_foreground_return();
        }
        let detail = if !stopped.is_empty() || direct_error.is_some() {
            let (audio, query_error) = match refresh() {
                Ok(source) => (Some(source), None),
                Err(error) => (None, Some(error)),
            };
            let planner = MutePlanner {
                registrations: if paused { targets } else { &[] },
                ..Default::default()
            };
            stopped
                .apply(
                    audio,
                    &mut names,
                    &planner,
                    live,
                    Scope::Stopped(&remaining, &exclusive),
                )
                .or_else(|| query_error.map(Into::into))
        } else {
            None
        };
        if !paused {
            self.queue
                .hand_off(&mut stopped.queue, registrations, owners);
        }
        let unresolved = !stopped.is_empty() || live.any(exclusive);
        let detail = stopped
            .pending_detail()
            .or(detail)
            .or(direct_error)
            .filter(|_| unresolved);
        // 일시 중지는 남은 복구를 이어 가고, 등록을 지우면 다른 등록에 넘긴 세션만 계속 관리
        if paused {
            self.keep_paused_recovery(&mut stopped, live);
        } else if unresolved {
            for session in live.snapshot().iter().filter(|s| exclusive_session(s)) {
                live.forget(session);
            }
        }
        self.background
            .keep_paused_registrations(stopped.background, registrations);
        self.joint_pauses = pairs;
        detail
    }
}
