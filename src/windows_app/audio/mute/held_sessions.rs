use super::super::observations::Observation;
use super::super::playback::PlaybackMode;
use super::super::session::SessionRecord;
use super::{LiveMutes, MutePass, OwnedSession, RecoveryQueue, SessionControl, sessions_for_pid};
use crate::config::{TargetLookup, TargetProcess};
use std::rc::Rc;
use windows::{
    Win32::Media::Audio::{AudioSessionState, AudioSessionStateExpired},
    core::Interface,
};

// 같은 세션이어도 다시 가져온 COM 인터페이스 주소는 다를 수 있음
fn previous_instance<'a>(
    previous: &'a [Rc<OwnedSession>],
    live: &LiveMutes,
    id: &str,
    pid: u32,
) -> Option<&'a OwnedSession> {
    match previous.binary_search_by(|s| s.record.instance_key().cmp(&(pid, Some(id)))) {
        Ok(index) => Some(&previous[index]),
        Err(_) => sessions_for_pid(previous, pid)
            .take_while(|s| s.record.instance.is_none())
            .find(|s| live.contains(s) && s.record.control.instance_id().as_deref() == Some(id))
            .map(Rc::as_ref),
    }
}

impl<'a> MutePass<'a> {
    // 같은 세션을 가리키는 새 핸들은 기존 핸들을 시도할 때까지 보류
    pub(super) fn unpaired(
        &mut self,
        control: SessionControl,
        name: Option<&str>,
        state: Option<AudioSessionState>,
        observed_id: Option<Rc<str>>,
        owned_pid: bool,
    ) -> Option<SessionRecord> {
        let token = control.identity_token();
        let pid = control.pid;
        if let Some(owned) = self.live.get(token) {
            let observation = self.seen.record(token);
            if control.alternate.is_some() {
                *observation = Observation::Replacement(control, false);
            } else if state.is_some()
                && matches!(observation, Observation::Seen)
                && owned.record.control.interface.as_raw() == control.interface.as_raw()
            {
                *observation = Observation::Live;
            }
            return None;
        }
        let instance = observed_id.or_else(|| owned_pid.then(|| control.instance_id()).flatten());
        if owned_pid
            && let Some(id) = instance.as_ref()
            && let Some(old) = previous_instance(self.previous, self.live, id, pid)
            && old.accepts_control(pid, name)
            && (self.live.contains(old) || self.seen.contains(old.record.token))
        {
            let replacement = self.seen.record(old.record.token);
            if !matches!(replacement, Observation::Replacement(..)) {
                let state = state.or_else(|| control.state().ok());
                if state != Some(AudioSessionStateExpired) {
                    *replacement = Observation::Replacement(control, state.is_some());
                }
            }
            self.seen.record(token);
            return None;
        }
        Some(SessionRecord {
            control,
            token,
            instance,
        })
    }

    fn retained(&self, session: &OwnedSession) -> bool {
        self.live.unchanged(self.previous) || self.live.contains(session)
    }

    pub(super) fn release_held(&mut self) -> Vec<&'a TargetProcess> {
        let mut retry_targets = Vec::new();
        // 전면 복귀 때 다른 장치의 조회를 기다리지 않도록, 아직 응답하는 핸들부터 해제
        for session in self.previous {
            let control = &session.record.control;
            let mode = self.planner.playback_mode(&session.owner.name, control.pid);
            if mode == PlaybackMode::UnknownFocus || !self.retained(session) {
                continue;
            }
            if (mode != PlaybackMode::Background || self.live.ending())
                && control.live_for_recovery() == Some(true)
                && self.live.set(session, false, None).is_ok()
            {
                self.background.record_mute_state(session, false);
                self.seen.record(session.record.token);
            } else if session.awaiting_release()
                || session.owner.exited()
                || mode == PlaybackMode::Restore
            {
                let [file, exact] = self.planner.registrations.recovery_targets(
                    &session.owner.name,
                    Some(control.pid),
                    false,
                );
                retry_targets.extend(file.or(exact));
            }
        }
        retry_targets
    }

    pub(super) fn refresh_held(&mut self, recovery: &mut RecoveryQueue, inventory_complete: bool) {
        for original in self.previous {
            let mut session = if self.live.unchanged(self.previous) {
                original.clone()
            } else if let Some(current) = self.live.get(original.record.token) {
                current
            } else {
                continue;
            };
            let mode = self
                .planner
                .playback_mode(&original.owner.name, original.record.control.pid);
            if mode == PlaybackMode::UnknownFocus {
                continue;
            }
            let wanted = mode == PlaybackMode::Background && !self.live.ending();
            let observation = self.seen.take(original.record.token);
            let result = self.apply_owned(&mut session, observation, wanted);
            if wanted
                && !self.retained(&session)
                && (result.is_err() || (!self.live.ending() && !session.ended()))
                && let Some(game) = self
                    .background
                    .find_game(&session.owner.name, session.record.control.pid)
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
                        self.retire_session(&session, false, recovery);
                    } else {
                        self.failure.get_or_insert(error);
                    }
                }
            }
        }
    }

    pub(super) fn retire_session(
        &mut self,
        session: &OwnedSession,
        output_removed: bool,
        recovery: &mut RecoveryQueue,
    ) {
        let Some(session) = self.live.forget(session) else {
            return;
        };
        let control = &session.record.control;
        let stopped = !matches!(self.scope, super::Scope::Exit)
            && !self.planner.monitors(&session.owner.name, control.pid);
        if output_removed && control.muted() == Ok(false) {
            return;
        }
        let exited = session.owner.exited();
        let handled_elsewhere = if session.has_confirmed_mute() {
            !exited && self.background.defer_failed_unmute(&session)
        } else {
            // 같은 프로세스에 복구할 핸들이 남아 있으면 등록 전체를 다시 찾지 않음
            self.live
                .any(|n, p| n == &*session.owner.name && p == control.pid)
        };
        let retry = !handled_elsewhere && (session.awaiting_release() || exited || stopped);
        let pid = (!exited).then_some(control.pid);
        let resume = retry && !exited && !self.planner.registrations.is_empty();
        let resumed = recovery.retire_control(&session.owner.name, control, resume);
        if retry && !resumed {
            recovery.retries.push((session.owner.name.clone(), pid));
        }
    }

    fn apply_owned(
        &self,
        session: &mut Rc<OwnedSession>,
        observation: Observation,
        wanted: bool,
    ) -> Result<bool, String> {
        let apply = |s: &OwnedSession, observed, verified: bool| {
            let mute = if verified {
                wanted && !s.owner.exited()
            } else {
                wanted && !s.ended()
            };
            self.live.set(s, mute, observed)
        };
        let Observation::Replacement(mut control, mut verified) = observation else {
            return apply(session, None, matches!(observation, Observation::Live));
        };
        let current_is_live = session.record.control.live_for_recovery() == Some(true);
        let remuting = wanted && !session.owner.exited() && !self.live.ending();
        let first = current_is_live.then(|| self.live.set(session, remuting, None));
        let (volume, observed) = match first {
            Some(Ok(muted)) => return Ok(muted),
            Some(Err(error)) if remuting && !self.live.ending() => {
                // 앞서 확인한 상태가 다른 핸들의 것일 수 있음
                verified &= control.alternate.is_none();
                control = control
                    .untried_handle(&session.record.control)
                    .ok_or(error)?;
                let (volume, muted) = control.read_volume(std::convert::identity)?;
                if muted {
                    return Ok(self.live.contains(session));
                }
                (volume, Some(false))
            }
            _ => session.read_volume(&control)?,
        };
        let record = SessionRecord::capture(control, None, session.record.instance.clone());
        let next = self.live.remember(
            session.owner.clone(),
            session.output.clone(),
            record,
            Some(volume),
            Some(session),
        );
        let result = apply(&next, observed, verified);
        if result.is_err() && current_is_live && self.live.contains(&next) {
            // 새 핸들로도 상태를 바꾸지 못하면 아직 살아 있는 기존 핸들로 다음에 재시도
            self.live.track(session, Some(&next));
        } else {
            *session = next;
        }
        result
    }
}
