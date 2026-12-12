use super::super::{
    keep_available,
    playback::PlaybackRestore,
    session::{SessionControl, SessionRecord, VolumeReading},
};
use super::{MutePass, PlaybackMode};
use std::convert::identity;
use std::rc::Rc;

impl MutePass<'_> {
    pub(super) fn apply_new(
        &mut self,
        name: &str,
        output: &str,
        control: SessionControl,
        token: usize,
        recovery_mode: Option<PlaybackMode>,
        instance: Option<Rc<str>>,
    ) {
        let inherited = recovery_mode.is_some();
        let wanted =
            !inherited || (recovery_mode == Some(PlaybackMode::Background) && !self.live.ending());
        let retain = recovery_mode == Some(PlaybackMode::UnknownFocus)
            || (inherited
                && self
                    .release_only
                    .is_some_and(|release| !release(name, control.pid)));
        if retain && self.live.known_control(&control).is_some() {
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
                .remember_independent(&control, output);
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
        let record = SessionRecord::capture(control, Some(token), instance);
        let session = self.live.remember(name, output, record, volume, None);
        self.seen.entry(token).or_default();
        if observed.is_none() || retain {
            return;
        }
        match self.live.set(&session, wanted, observed) {
            Ok(true) => self.background.record_mute_state(&session, true),
            result => {
                if wanted && observed == Some(false) && !self.live.contains(token) {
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

    pub(super) fn restore_playback_stream(
        &mut self,
        name: &str,
        output: &str,
        control: &SessionControl,
        known: bool,
        reading: Option<VolumeReading>,
    ) -> PlaybackRestore {
        let read = || reading.unwrap_or_else(|| control.read_volume(identity));
        if self.planner.foreground.name.is_none()
            && self.planner.playback_mode(name, control.pid) == PlaybackMode::UnknownFocus
        {
            return if matches!(read(), Ok((_, false))) {
                PlaybackRestore::AlreadyAudible
            } else {
                PlaybackRestore::Unavailable
            };
        }
        if self.live.known_control(control).is_some() {
            return PlaybackRestore::Pending;
        }
        let token = control.identity_token();
        if self.seen.contains_key(&token) {
            return PlaybackRestore::Restored;
        }
        let volume = match keep_available(read(), &mut self.failure) {
            Some((volume, true)) => Some(volume),
            Some((_, false)) => return PlaybackRestore::AlreadyAudible,
            None if known => None,
            None => return PlaybackRestore::Unavailable,
        };
        let confirmed = volume.is_some();
        let record = SessionRecord::capture(control.clone(), Some(token), None);
        let session = self.live.remember(name, output, record, volume, None);
        if !confirmed {
            return PlaybackRestore::Pending;
        }
        match self.live.set(&session, false, Some(true)) {
            Ok(_) => PlaybackRestore::Restored,
            Err(error) => {
                self.failure.get_or_insert(error);
                PlaybackRestore::Pending
            }
        }
    }
}
