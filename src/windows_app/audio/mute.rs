use super::live::{LiveMutes, OwnedSession, sessions_for_pid};
use super::playback::{BackgroundMutes, RestoreBlock};
use super::recovery::{MuteRecovery, RecoveryInventory, RecoveryQueue};
use super::session::{SessionControl, SessionVisit};
use super::{SessionSource, observations::Observations};
use crate::config::TargetProcess;
use crate::engine::MutePlanner;
use crate::windows_app::process::ProcessNameResolver;
use std::rc::Rc;
mod discovered_sessions;
mod held_sessions;
mod stop;

pub(in crate::windows_app) fn apply_mute_plan<S: SessionSource>(
    audio: Option<S>,
    process_names: &mut ProcessNameResolver,
    planner: &MutePlanner<'_>,
    live: &LiveMutes,
    recovery: &mut MuteRecovery,
    exiting: bool,
) -> Option<String> {
    let mode = if exiting { Scope::Exit } else { Scope::All };
    recovery.apply(audio, process_names, planner, live, mode)
}

enum Scope<'a> {
    All,
    Exit,
    Stopped(&'a [Rc<OwnedSession>], &'a dyn Fn(&str, u32) -> bool),
}

struct MutePass<'a> {
    planner: &'a MutePlanner<'a>,
    live: &'a LiveMutes,
    previous: &'a [Rc<OwnedSession>],
    scope: Scope<'a>,
    background: &'a mut BackgroundMutes,
    // 같은 세션을 두 번 처리하지 않도록 토큰을 기록하고, 음소거 또는 해제에 실패하면 다른 핸들로 재시도
    seen: &'a mut Observations,
    startup: RecoveryInventory,
    deferred: Vec<(String, SessionControl, Option<&'a str>)>,
    failure: Option<String>,
}

impl MuteRecovery {
    fn apply<S: SessionSource>(
        &mut self,
        audio: Option<S>,
        names: &mut ProcessNameResolver,
        planner: &MutePlanner<'_>,
        live: &LiveMutes,
        scope: Scope<'_>,
    ) -> Option<String> {
        let all;
        let previous = match scope {
            Scope::Stopped(remaining, _) => remaining,
            _ => {
                all = live.snapshot();
                &all
            }
        };
        MutePass {
            planner,
            live,
            previous,
            scope,
            background: &mut self.background,
            seen: &mut self.observations,
            startup: RecoveryInventory::default(),
            deferred: Vec::new(),
            failure: None,
        }
        .run(audio, names, &mut self.queue)
    }
}

impl<'a> MutePass<'a> {
    fn run<S: SessionSource>(
        mut self,
        audio: Option<S>,
        names: &mut ProcessNameResolver,
        recovery: &mut RecoveryQueue,
    ) -> Option<String> {
        let lost_output = |id: &str, generation: u64| {
            audio
                .as_ref()
                .is_some_and(|source| source.lost_output(id, generation))
        };
        // 창 전환이나 프로세스 종료로 기존 추적을 정리하기 전에 마지막 해제 실패를 반영
        for session in self.previous {
            session.record.control.clear_failed_id();
            if lost_output(&session.output, session.record.control.output_generation) {
                self.retire_session(session, true, recovery);
            }
        }
        self.background
            .begin_scan(self.planner, lost_output, &mut recovery.retries);
        let retry_targets = self.release_held();
        if !self.planner.registrations.is_empty() {
            recovery.arm_retries(self.planner.registrations);
        }
        let enumeration =
            audio.map(|source| self.enumerate(source, names, recovery, &retry_targets));
        let enumerated = matches!(enumeration, Some(Ok(())));
        let inventory_complete = self.startup.finish_enumeration(enumerated);
        let final_inventory = matches!(self.scope, Scope::Exit) && inventory_complete;
        if let Some(Err(error)) = enumeration {
            self.failure.get_or_insert_with(|| error.into_owned());
        }
        if !inventory_complete {
            self.background
                .mark_unverified_outputs(|id| self.startup.unverified(id));
        }
        self.refresh_held(recovery, inventory_complete);
        if !self.planner.registrations.is_empty() {
            recovery.arm_retries(self.planner.registrations);
        }
        for (output, control, name) in std::mem::take(&mut self.deferred) {
            self.visit_session(&output, control, name, recovery);
        }
        for held in recovery.held_sessions() {
            if !self.startup.identified.contains(&held.session.token)
                && let Some(name) = held.process_name::<S>(names)
            {
                self.visit_session(
                    &held.output,
                    held.session.control.clone(),
                    Some(name),
                    recovery,
                );
            }
        }
        let mut matches_name =
            |pid, expected: &str| S::process_name(names, pid).map(|name| name == expected);
        let blocked =
            recovery.finish_inventory(self.startup, self.live, final_inventory, &mut matches_name);
        let deferred = self.background.finish_scan(
            final_inventory,
            &mut recovery.retries,
            matches_name,
            &mut super::playback::Restore {
                planner: self.planner,
                live: self.live,
                seen: self.seen,
                failure: &mut self.failure,
                unreadable: false,
            },
        );
        self.seen.reset();
        self.failure
            .or_else(|| deferred.or(blocked).map(RestoreBlock::detail))
    }
    fn enumerate<S: SessionSource>(
        &mut self,
        source: S,
        names: &mut ProcessNameResolver,
        recovery: &RecoveryQueue,
        retry: &[&'a TargetProcess],
    ) -> super::Result<()> {
        let matcher = self.planner.targets;
        let all = matcher.needs_all_session_process_names()
            || (matcher.is_empty() && self.background.armed())
            || retry.iter().any(|t| t.pid.is_none());
        let resolve =
            all || !matcher.is_empty() || !recovery.is_empty() || !self.previous.is_empty();
        source.visit_controls(resolve, &mut |output, event| match event {
            SessionVisit::ScannedOutput => self.startup.record_output(output, false),
            SessionVisit::Unreadable(error) => {
                self.startup.record_output(output, true);
                if !matches!(self.scope, Scope::Stopped(..))
                    || self.background.armed()
                    || recovery.searches_output(output)
                {
                    self.failure.get_or_insert_with(|| error.into_owned());
                }
            }
            SessionVisit::Session(mut control, reported) => {
                let pid = control.pid;
                let relevant = all
                    || matcher.has_pid_target(pid)
                    || sessions_for_pid(self.previous, pid).next().is_some()
                    || recovery.may_match_pid(pid);
                if pid == 0 || !relevant {
                    return;
                }
                control.output_generation = source.output_generation(output);
                let name = resolve
                    .then(|| S::session_name(names, &control, reported))
                    .flatten();
                // 이미 잡아 둔 핸들을 먼저 복구한 다음 같은 앱의 새 세션을 처리
                if let Some(target) = retry
                    .iter()
                    .find(|t| t.pid.is_none_or(|p| p == pid) && name.is_none_or(|n| n == &*t.name))
                    && !self.known_for_retry(&target.name, &control)
                {
                    self.deferred.push((
                        output.into(),
                        control,
                        name.map(|_| target.name.as_ref()),
                    ));
                } else {
                    self.visit_session(output, control, name, recovery);
                }
            }
        })
    }

    fn known_for_retry(&mut self, name: &str, control: &SessionControl) -> bool {
        // 이번에 ID를 읽지 못해도 이미 대조한 핸들은 기존 세션을 처리할 때 함께 시도
        self.background
            .find_game(name, control.pid)
            .is_some_and(|game| game.owns_handle(control.identity_token()))
            || self.live.known_control(control).is_some()
    }
}

#[cfg(test)]
mod tests;
