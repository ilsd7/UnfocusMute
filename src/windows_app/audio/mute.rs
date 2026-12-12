use super::SessionSource;
use super::live::{LiveMutes, OwnedSession, sessions_for_pid};
use super::playback::{BackgroundMutes, PlaybackMode, RestoreBlock};
use super::recovery::{MuteRecovery, RecoveryInventory};
use super::session::{PROCESS_NAME_UNAVAILABLE, SessionControl, SessionVisit};
use crate::config::{TargetLookup, TargetProcess};
use crate::engine::MutePlanner;
use crate::windows_app::process::ProcessNameResolver;
use std::collections::HashMap;
use std::rc::Rc;
use windows::Win32::Media::Audio::{AudioSessionStateActive, AudioSessionStateExpired};
use windows::core::Interface;

mod discovered_sessions;
mod held_sessions;
mod stop;

pub(in crate::windows_app) fn apply_mute_plan<S: SessionSource>(
    audio: Option<S>,
    process_names: ProcessNameResolver,
    planner: &MutePlanner<'_>,
    live: &LiveMutes,
    recovery: &mut MuteRecovery,
    exiting: bool,
) -> Option<String> {
    MutePass::new(planner, live, &live.snapshot(), exiting).run(audio, process_names, recovery)
}

type ReleaseFilter<'a> = &'a dyn Fn(&str, u32) -> bool;

struct MutePass<'a> {
    planner: &'a MutePlanner<'a>,
    live: &'a LiveMutes,
    previous: &'a [Rc<OwnedSession>],
    release_only: Option<ReleaseFilter<'a>>,
    exiting: bool,
    background: BackgroundMutes,
    // 같은 세션을 두 번 처리하지 않도록 토큰을 기록하고, 음소거 또는 해제에 실패하면 다른 핸들로 재시도
    seen: HashMap<usize, Observation>,
    startup: RecoveryInventory,
    deferred: Vec<(String, SessionControl, Option<&'a str>)>,
    failure: Option<String>,
}

#[derive(Default)]
enum Observation {
    #[default]
    Seen,
    Live,
    Replacement(SessionControl, bool),
}

impl<'a> MutePass<'a> {
    fn new(
        planner: &'a MutePlanner<'a>,
        live: &'a LiveMutes,
        previous: &'a [Rc<OwnedSession>],
        exiting: bool,
    ) -> Self {
        Self {
            planner,
            live,
            previous,
            release_only: None,
            exiting,
            background: BackgroundMutes::default(),
            seen: HashMap::new(),
            startup: RecoveryInventory::default(),
            deferred: Vec::new(),
            failure: None,
        }
    }

    fn retire_session(&mut self, token: usize, output_removed: bool, recovery: &mut MuteRecovery) {
        let Some(session) = self.live.forget(token) else {
            return;
        };
        let control = &session.record.control;
        let stopped = !self.exiting && !self.planner.targets.matches(&session.name, control.pid);
        if output_removed && control.muted() == Ok(false) {
            return;
        }
        let exited = session.process_exited();
        let handled_elsewhere = if session.has_confirmed_mute() {
            !exited && self.background.defer_failed_unmute(&session)
        } else {
            // 같은 프로세스에 복구할 핸들이 남아 있으면 등록 전체를 다시 찾지 않음
            self.live.any(|n, p| n == session.name && p == control.pid)
        };
        let retry = !handled_elsewhere && (session.awaiting_release() || exited || stopped);
        let pid = (!exited).then_some(control.pid);
        let resume = retry && !exited && !self.planner.registrations.is_empty();
        let resumed = recovery.retire_control(&session.name, control, resume);
        if retry && !resumed {
            recovery
                .retry_registrations
                .push((session.name.clone(), pid));
        }
    }

    fn run<S: SessionSource>(
        mut self,
        audio: Option<S>,
        mut names: ProcessNameResolver,
        recovery: &mut MuteRecovery,
    ) -> Option<String> {
        self.background = std::mem::take(&mut recovery.background);
        let lost_output = |id: &str, generation: u64| {
            audio
                .as_ref()
                .is_some_and(|source| source.lost_output(id, generation))
        };
        // 창 전환이나 프로세스 종료로 기존 추적을 정리하기 전에 마지막 해제 실패를 반영
        for session in self.previous {
            session.record.control.clear_failed_id();
            if lost_output(&session.output, session.record.control.output_generation) {
                self.retire_session(session.record.token, true, recovery);
            }
        }
        self.background
            .begin_scan(self.planner, lost_output, &mut recovery.retry_registrations);
        let matcher = self.planner.targets;
        let mut retry_targets = Vec::new();
        // 전면 복귀 때 다른 장치의 조회를 기다리지 않도록, 아직 응답하는 핸들부터 해제
        for session in self.previous {
            let control = &session.record.control;
            let mode = self.planner.playback_mode(&session.name, control.pid);
            if mode == PlaybackMode::UnknownFocus || !self.live.contains(session.record.token) {
                continue;
            }
            if (mode != PlaybackMode::Background || self.live.ending())
                && control.live_for_recovery() == Some(true)
                && self.live.set(session, false, None).is_ok()
            {
                self.background.record_mute_state(session, false);
                self.seen.entry(session.record.token).or_default();
            } else if session.awaiting_release()
                || session.process_exited()
                || mode == PlaybackMode::Restore
            {
                let [file, exact] = self.planner.registrations.recovery_targets(
                    &session.name,
                    Some(control.pid),
                    false,
                );
                retry_targets.extend(file.or(exact));
            }
        }
        self.arm_retries(recovery);
        let result = audio.map(|audio| {
            let previous = self.previous;
            let all_sessions = matcher.needs_all_session_process_names()
                || (matcher.is_empty() && self.background.armed())
                || retry_targets.iter().any(|t| t.pid.is_none());
            let resolve_names =
                all_sessions || !matcher.is_empty() || !recovery.is_empty() || !previous.is_empty();
            let include_pid: &dyn Fn(u32) -> bool = &|pid| {
                matcher.has_pid_target(pid)
                    || sessions_for_pid(previous, pid).next().is_some()
                    || recovery.may_match_pid(pid)
            };
            audio.visit_sessions(
                resolve_names.then_some(&mut names),
                (!all_sessions).then_some(include_pid),
                &mut |output, visit| self.visit(output, visit, &retry_targets, recovery),
            )
        });
        self.finish::<S>(recovery, result, &mut names)
    }

    fn known_for_retry(&mut self, name: &str, control: &SessionControl) -> bool {
        // 이번에 ID를 읽지 못해도 이미 대조한 핸들은 기존 세션을 처리할 때 함께 시도
        self.background
            .find_game(name, control.pid)
            .is_some_and(|game| game.owns_handle(control.identity_token()))
            || self.live.known_control(control).is_some()
    }

    fn arm_retries(&self, recovery: &mut MuteRecovery) {
        if !self.planner.registrations.is_empty() {
            recovery.arm_retries(self.planner.registrations);
        }
    }

    fn visit(
        &mut self,
        output: &str,
        visit: SessionVisit<'_>,
        retry_targets: &[&'a TargetProcess],
        recovery: &MuteRecovery,
    ) {
        match visit {
            SessionVisit::ScannedOutput => self.startup.record_output(output, false),
            SessionVisit::Unreadable(error) => {
                self.startup.record_output(output, true);
                if self.release_only.is_none()
                    || self.background.armed()
                    || recovery.searches_output(output)
                {
                    self.failure.get_or_insert_with(|| error.into_owned());
                }
            }
            SessionVisit::Session(control, name) => {
                // 기존 핸들로 소리를 돌려줄 수 있는지 확인한 뒤 같은 앱의 새 세션을 처리
                if let Some(target) = retry_targets.iter().find(|t| {
                    t.pid.is_none_or(|p| p == control.pid) && name.is_none_or(|n| n == &*t.name)
                }) && !self.known_for_retry(&target.name, &control)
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
        }
    }

    fn visit_session(
        &mut self,
        output: &str,
        control: SessionControl,
        name: Option<&str>,
        recovery: &MuteRecovery,
    ) {
        let pid = control.pid;
        let mut previous = sessions_for_pid(self.previous, pid).peekable();
        let owned_pid = previous.peek().is_some();
        // 같은 프로세스가 살아 있으면 출력 전환 중 이름을 다시 읽지 못해도 기존 이름을 쓸 수 있음
        let name = name.or_else(|| previous.find_map(|s| s.process_name_for(pid)));
        let held_name = if name.is_none() {
            self.background
                .process_name(pid)
                .map(str::to_owned)
                .or_else(|| {
                    self.release_only
                        .and_then(|_| self.live.known_control(&control))
                        .map(|s| s.name.clone())
                })
        } else {
            None
        };
        let name = name.or(held_name.as_deref());
        let matcher = self.planner.targets;
        let target = name.map_or(PlaybackMode::Restore, |n| {
            self.planner.playback_mode(n, pid)
        });
        let mut state = None;
        let startup = name
            .and_then(|n| recovery.identify(output, Some(n), &control, &mut self.startup))
            .filter(|n| {
                let Some(game) = self.background.find_game(n, pid) else {
                    return true;
                };
                match game.preserves_mute(output, &control) {
                    Ok(preserve) => !preserve,
                    Err(reason) => {
                        if matches!(target, PlaybackMode::Restore | PlaybackMode::Foreground) {
                            state = control.state().ok();
                            if state != Some(AudioSessionStateExpired)
                                && control.muted() != Ok(false)
                            {
                                self.startup.blocked.push((Rc::clone(n), pid, reason));
                            }
                        }
                        false
                    }
                }
            });
        let mode = if self.live.ending()
            || (target == PlaybackMode::Foreground && (startup.is_some() || owned_pid))
        {
            PlaybackMode::Restore
        } else {
            target
        };
        let manage = startup.is_some() || mode == PlaybackMode::Background;
        let mut observed_id = None;
        if let Some(name) = name
            && (startup.is_some()
                || target != PlaybackMode::Restore
                || (matcher.is_empty() && self.background.pending().any(|(_, p)| p == pid)))
        {
            state = state.or_else(|| control.state().ok());
            if state == Some(AudioSessionStateExpired) {
                return;
            }
            if let Some(registered_name) = startup {
                self.startup.found.push((
                    Rc::from(output),
                    registered_name.clone(),
                    control.clone(),
                ));
            }
            let active = state.map(|state| state == AudioSessionStateActive);
            let game = if matches!(mode, PlaybackMode::Restore | PlaybackMode::UnknownFocus) {
                self.background.find_game(name, pid)
            } else {
                Some(self.background.track_game(name, pid))
            };
            if let Some(game) = game {
                observed_id = game.observe(&control, output, mode, active);
            }
        }
        if !owned_pid && !manage {
            if name.is_none() {
                self.missing_name(output, control, recovery);
            }
            return;
        }
        let token = control.identity_token();
        if let Some(owned) = self.live.get(token) {
            let observation = self.seen.entry(token).or_default();
            if control.alternate.is_some() {
                *observation = Observation::Replacement(control, false);
            } else if state.is_some()
                && matches!(observation, Observation::Seen)
                && owned.record.control.interface.as_raw() == control.interface.as_raw()
            {
                *observation = Observation::Live;
            }
            return;
        }
        let fresh_id = (owned_pid && observed_id.is_none())
            .then(|| control.instance_id())
            .flatten();
        if owned_pid
            && let Some(id) = observed_id.or(fresh_id.as_ref())
            && let Some(old) = held_sessions::previous_instance(self.previous, self.live, id, pid)
            && old.accepts_control(pid, name)
            && (self.live.contains(old.record.token) || self.seen.contains_key(&old.record.token))
        {
            let replacement = self.seen.entry(old.record.token).or_default();
            if !matches!(replacement, Observation::Replacement(..)) {
                let state = state.or_else(|| control.state().ok());
                if state != Some(AudioSessionStateExpired) {
                    *replacement = Observation::Replacement(control, state.is_some());
                }
            }
            self.seen.entry(token).or_default();
            return;
        }
        let Some(name) = name else {
            return self.missing_name(output, control, recovery);
        };
        if manage && !self.seen.contains_key(&token) {
            let instance = fresh_id.or_else(|| observed_id.cloned());
            self.apply_new(
                name,
                output,
                control,
                token,
                startup.map(|_| target),
                instance,
            );
        }
    }

    fn missing_name(&mut self, output: &str, control: SessionControl, recovery: &MuteRecovery) {
        let pid = control.pid;
        let pending = recovery.needs_name(output, &control);
        let matcher = self.planner.targets;
        let registered_pid = matcher.has_pid_target(pid);
        let possible_target = registered_pid || matcher.needs_all_session_process_names();
        if (possible_target || pending) && !control.expired().unwrap_or(false) {
            let needs_restore = pending && control.muted().unwrap_or(true);
            if (needs_restore && self.release_only.is_none()) || registered_pid {
                self.failure
                    .get_or_insert_with(|| PROCESS_NAME_UNAVAILABLE.to_owned());
            }
            if needs_restore {
                self.startup.unidentified.push((output.into(), control));
            } else if pending {
                recovery.identify(output, None, &control, &mut self.startup);
            }
        }
    }

    fn finish<S: SessionSource>(
        mut self,
        recovery: &mut MuteRecovery,
        enumeration: Option<super::Result<()>>,
        names: &mut ProcessNameResolver,
    ) -> Option<String> {
        let enumerated = matches!(enumeration, Some(Ok(())));
        let inventory_complete = self.startup.finish_enumeration(enumerated);
        let final_inventory = self.exiting && inventory_complete;
        if let Some(Err(error)) = enumeration {
            self.failure.get_or_insert_with(|| error.into_owned());
        }
        if !inventory_complete {
            self.background
                .mark_unverified_outputs(|id| self.startup.unverified(id));
        }
        for original in self.previous {
            let Some(mut session) = self.live.get(original.record.token) else {
                continue;
            };
            let mode = self
                .planner
                .playback_mode(&original.name, original.record.control.pid);
            if mode == PlaybackMode::UnknownFocus {
                continue;
            }
            let wanted = mode == PlaybackMode::Background && !self.live.ending();
            let observation = self
                .seen
                .get_mut(&original.record.token)
                .map(std::mem::take)
                .unwrap_or_default();
            let result = self.apply_owned(&mut session, observation, wanted);
            let token = session.record.token;
            if wanted
                && !self.live.contains(token)
                && (result.is_err() || (!self.live.ending() && !session.ended()))
                && let Some(game) = self
                    .background
                    .find_game(&session.name, session.record.control.pid)
            {
                game.lost_mute(&session);
            }
            match result {
                Ok(muted) => {
                    if muted || !session.ended() {
                        self.background.record_mute_state(&session, muted);
                    }
                }
                Err(error) => {
                    if session.record.control.expired() == Ok(true)
                        || (inventory_complete && session.disconnected_after_error())
                    {
                        self.retire_session(token, false, recovery);
                    } else {
                        self.failure.get_or_insert(error);
                    }
                }
            }
        }
        self.arm_retries(recovery);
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
        let blocked = recovery.finish_inventory(
            std::mem::take(&mut self.startup),
            self.live,
            final_inventory,
            &mut matches_name,
        );
        let mut background = std::mem::take(&mut self.background);
        let deferred = background.finish_scan(
            self.planner,
            final_inventory,
            &mut recovery.retry_registrations,
            matches_name,
            &mut |name, output, control, known, reading| {
                self.restore_playback_stream(name, output, control, known, reading)
            },
        );
        recovery.background = background;
        self.failure
            .or_else(|| deferred.or(blocked).map(RestoreBlock::detail))
    }
}

#[cfg(test)]
mod tests;
