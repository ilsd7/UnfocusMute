use super::super::{
    keep_available,
    playback::PlaybackMode,
    session::{PROCESS_NAME_UNAVAILABLE, SessionControl, SessionRecord},
};
use super::{MutePass, RecoveryQueue, Scope, sessions_for_pid};
use std::convert::identity;
use windows::Win32::Media::Audio::{AudioSessionStateActive, AudioSessionStateExpired};

impl MutePass<'_> {
    pub(super) fn visit_session(
        &mut self,
        output: &str,
        control: SessionControl,
        name: Option<&str>,
        recovery: &RecoveryQueue,
    ) {
        let pid = control.pid;
        let mut previous = sessions_for_pid(self.previous, pid).peekable();
        let owned_pid = previous.peek().is_some();
        // 같은 프로세스가 살아 있으면 출력 전환 중 이름을 다시 읽지 못해도 기존 이름을 쓸 수 있음
        let name = name.or_else(|| previous.find_map(|s| s.process_name_for(pid)));
        let held_name = if name.is_none() {
            self.background.process_name(pid).cloned().or_else(|| {
                matches!(self.scope, Scope::Stopped(..))
                    .then(|| self.live.known_control(&control))
                    .flatten()
                    .map(|s| s.owner.name.clone())
            })
        } else {
            None
        };
        let Some(name) = name.or(held_name.as_deref()) else {
            // 이름을 못 읽어도 이전에 같은 PID로 보관한 세션과 비교할 수 있음
            if !owned_pid {
                self.missing_name(output, control, recovery);
            } else if let Some(record) = self.unpaired(control, None, None, None, true) {
                self.missing_name(output, record.control, recovery);
            }
            return;
        };

        let target = self.planner.playback_mode(name, pid);
        let mut state = None;
        let mut startup = recovery.identify(output, Some(name), &control, &mut self.startup);
        if let Some(registered) = startup
            && let Some(game) = self.background.find_game(name, pid)
        {
            match game.preserves_mute(output, &control) {
                Ok(false) => {}
                Ok(true) => startup = None,
                Err(reason) => {
                    startup = None;
                    if matches!(target, PlaybackMode::Restore | PlaybackMode::Foreground) {
                        state = control.state().ok();
                        if state != Some(AudioSessionStateExpired) && control.muted() != Ok(false) {
                            self.startup.blocked.push((registered.clone(), pid, reason));
                        }
                    }
                }
            }
        }

        let mode = if self.live.ending()
            || (target == PlaybackMode::Foreground && (startup.is_some() || owned_pid))
        {
            PlaybackMode::Restore
        } else {
            target
        };
        let manage = startup.is_some() || mode == PlaybackMode::Background;
        let mut observed_id = None;
        if startup.is_some()
            || target != PlaybackMode::Restore
            || (self.planner.targets.is_empty() && self.background.pending().any(|(_, p)| p == pid))
        {
            state = state.or_else(|| control.state().ok());
            if state == Some(AudioSessionStateExpired) {
                return;
            }
            if let Some(registered_name) = startup {
                self.startup
                    .found
                    .push((output.into(), registered_name.clone(), control.clone()));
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
            return;
        }
        let observed_id = observed_id.cloned();
        if let Some(record) = self.unpaired(control, Some(name), state, observed_id, owned_pid)
            && manage
            && !self.seen.contains(record.token)
        {
            self.apply_new(name, output, record, startup.map(|_| target));
        }
    }

    fn missing_name(&mut self, output: &str, control: SessionControl, recovery: &RecoveryQueue) {
        let pid = control.pid;
        let pending = recovery.needs_name(output, &control);
        let matcher = self.planner.targets;
        let registered_pid = matcher.has_pid_target(pid);
        let possible_target = registered_pid || matcher.needs_all_session_process_names();
        if (possible_target || pending) && !control.expired().unwrap_or(false) {
            let needs_restore = pending && control.muted().unwrap_or(true);
            if (needs_restore && !matches!(self.scope, Scope::Stopped(..))) || registered_pid {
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

    fn apply_new(
        &mut self,
        name: &str,
        output: &str,
        mut record: SessionRecord,
        recovery_mode: Option<PlaybackMode>,
    ) {
        let control = &record.control;
        let token = record.token;
        let inherited = recovery_mode.is_some();
        let wanted =
            !inherited || (recovery_mode == Some(PlaybackMode::Background) && !self.live.ending());
        let retain = recovery_mode == Some(PlaybackMode::UnknownFocus)
            || (inherited
                && matches!(self.scope, Scope::Stopped(_, release) if !release(name, control.pid)));
        if retain && self.live.known_control(control).is_some() {
            return;
        }
        if matches!(
            recovery_mode,
            Some(PlaybackMode::Foreground | PlaybackMode::UnknownFocus)
        ) && !self.live.ending()
        {
            // 복구를 미룬 세션도 다음 장치 전환에서 새 후보로 오인하지 않도록 기억
            self.background
                .track_game(name, control.pid)
                .remember_independent(control, output);
        }
        let reading = control.read_volume(identity);
        let reading = if retain {
            reading.ok()
        } else {
            keep_available(reading, &mut self.failure)
        };
        let (volume, observed) = match reading {
            Some((volume, true)) if inherited => (Some(volume), Some(true)),
            Some((_, true)) | None if !inherited => {
                if let Some(game) = self.background.find_game(name, control.pid) {
                    game.preserve_existing_mute(token);
                }
                return;
            }
            Some((volume, false)) if wanted && !self.live.ending() => (Some(volume), Some(false)),
            // 복구 대상은 음소거 여부를 못 읽어도 핸들을 보관해 다음 조회에서 다시 확인
            None if inherited => (None, None),
            _ => return,
        };

        // SetMute 도중에 Windows 종료 알림이 올 수 있어 복구할 세션부터 기록
        record.instance = record.instance.or_else(|| control.instance_id());
        let session = self.live.remember(
            self.background.owner(name, record.control.pid),
            output.into(),
            record,
            volume,
            None,
        );
        self.seen.record(token);
        if observed.is_none() || retain {
            return;
        }
        match self.live.set(&session, wanted, observed) {
            Ok(true) => self.background.record_mute_state(&session, true),
            result => {
                if wanted && observed == Some(false) && !self.live.contains(&session) {
                    let control = &session.record.control;
                    self.background
                        .track_game(name, control.pid)
                        .remember_independent(control, output);
                }
                if let Err(error) = result {
                    self.failure.get_or_insert(error);
                }
            }
        }
    }
}
