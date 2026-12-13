use super::super::{
    keep_available,
    live::LiveMutes,
    observations::Observations,
    session::{SessionRecord, VolumeReading},
};
use super::{PlaybackMode, SessionControl, SessionOwner};
use crate::engine::MutePlanner;
use std::{convert::identity, rc::Rc};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PlaybackRestore {
    Restored,
    AlreadyAudible,
    Pending,
    Unavailable,
}

pub(in crate::windows_app::audio) struct Restore<'a> {
    pub(in crate::windows_app::audio) planner: &'a MutePlanner<'a>,
    pub(in crate::windows_app::audio) live: &'a LiveMutes,
    pub(in crate::windows_app::audio) seen: &'a Observations,
    pub(in crate::windows_app::audio) failure: &'a mut Option<String>,
    pub(in crate::windows_app::audio) unreadable: bool,
}

impl Restore<'_> {
    pub(super) fn apply(
        &mut self,
        owner: &Rc<SessionOwner>,
        output: &str,
        control: &SessionControl,
        known: bool,
        reading: Option<VolumeReading>,
    ) -> PlaybackRestore {
        let read = || reading.unwrap_or_else(|| control.read_volume(identity));
        if self.planner.foreground.name.is_none()
            && self.planner.playback_mode(&owner.name, control.pid) == PlaybackMode::UnknownFocus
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
        if self.seen.contains(token) {
            return PlaybackRestore::Restored;
        }
        let volume = match keep_available(read(), self.failure) {
            Some((volume, true)) => Some(volume),
            Some((_, false)) => return PlaybackRestore::AlreadyAudible,
            None if known => None,
            None => return PlaybackRestore::Unavailable,
        };
        let confirmed = volume.is_some();
        let record = SessionRecord::capture(control.clone(), Some(token), None);
        let session = self
            .live
            .remember(owner.share(), output.into(), record, volume, None);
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
