use super::{
    OwnedSession, PlaybackPhase, PlaybackRestore, RestoreBlock, RestoreStream, SessionControl,
};
use crate::windows_app::audio::session::VolumeReading;
use std::cell::OnceCell;
use std::rc::Rc;
use windows::core::HRESULT;

pub(super) struct PlaybackStream {
    pub(super) control: Option<SessionControl>,
    // 같은 세션의 COM 핸들이 바뀌어도 다른 출력에서 함께 봤던 기록은 유지
    pub(super) key: usize,
    pub(super) instance: Option<Rc<str>>,
    pub(super) output: String,
    pub(super) kind: StreamKind,
    pub(super) source: StreamSource,
    pub(super) observed: Observation,
    pub(super) checks: HandleChecks,
    pub(super) separate_handles: Vec<usize>,
    // 이 핸들에서 소리를 처음 확인했을 때 이미 다른 세션으로 채워져 있던 자리
    pub(super) covered_at_arrival: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum StreamSource {
    Other,
    ContinuedReplacement,
    ContinuousOriginal,
    DisplacedOriginal,
}

impl StreamSource {
    pub(super) fn is_original(self) -> bool {
        matches!(self, Self::ContinuousOriginal | Self::DisplacedOriginal)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Observation {
    OutputRemoved,
    Missing,
    Unverified,
    StateUnknown,
    Idle,
    Active,
}

impl Observation {
    pub(super) fn present(self) -> bool {
        self == Self::StateUnknown || self.confirmed()
    }

    pub(super) fn confirmed(self) -> bool {
        matches!(self, Self::Idle | Self::Active)
    }
}

// 같은 출력에 ID를 모르는 후보가 여러 개 있어도 이전 핸들은 감시 주기마다 한 번만 확인
#[derive(Default)]
pub(super) struct HandleChecks {
    expired: OnceCell<bool>,
    muted: OnceCell<Result<bool, HRESULT>>,
}

impl PlaybackStream {
    fn expired(&self, control: &SessionControl) -> bool {
        *self
            .checks
            .expired
            .get_or_init(|| control.expired() == Ok(true))
    }

    pub(super) fn prior_mute_on(&self, output: &str) -> Option<RestoreBlock> {
        let control = self.control.as_ref()?;
        if self.output != output
            || self.observed == Observation::OutputRemoved
            || (!self.observed.confirmed() && self.expired(control))
        {
            return None;
        }
        // 이전 핸들에서 소리가 켜진 걸 확인해야 지금 꺼져 있는 후보와 구별 가능
        match self
            .checks
            .muted
            .get_or_init(|| control.muted().map_err(|e| e.code()))
        {
            Ok(false) => None,
            Ok(true) => Some(RestoreBlock::MissingId),
            Err(code) => Some(RestoreBlock::MuteRead(*code)),
        }
    }

    pub(super) fn can_replace(&self) -> bool {
        self.observed.present()
            && !self.source.is_original()
            && matches!(self.kind, StreamKind::Previous | StreamKind::Candidate)
    }

    pub(super) fn is_expired_candidate(&self) -> bool {
        self.kind == StreamKind::Candidate
            && self.control.is_none()
            && self.observed == Observation::Missing
    }

    pub(super) fn may_be_returning(&self) -> bool {
        matches!(
            self.kind,
            StreamKind::Candidate | StreamKind::AudibleCandidate
        ) || (self.kind == StreamKind::WasAudible && !self.source.is_original())
    }

    pub(super) fn has_handle(&self, token: usize) -> bool {
        self.control
            .as_ref()
            .is_some_and(|c| c.identity_token() == token)
    }

    pub(super) fn seen_apart(&self, other: &Self) -> bool {
        self.observed.confirmed() && other.observed.confirmed() && self.output != other.output
    }

    pub(super) fn could_alias(&self, other: &Self) -> bool {
        if let (Some(a), Some(b)) = (&self.instance, &other.instance) {
            return a == b;
        }
        !self.seen_apart(other)
            && !self.separate_handles.contains(&other.key)
            && !other.separate_handles.contains(&self.key)
    }

    pub(super) fn previous_original(&self) -> bool {
        self.kind == StreamKind::Previous && self.source.is_original()
    }

    pub(super) fn note_separate_handle(&mut self, key: usize) {
        if !self.separate_handles.contains(&key) {
            self.separate_handles.push(key);
        }
    }

    pub(super) fn restore(
        &mut self,
        name: &str,
        apply: &mut RestoreStream<'_>,
        known: bool,
        reading: Option<VolumeReading>,
    ) -> bool {
        let Some(control) = &self.control else {
            return false;
        };
        let result = apply(name, &self.output, control, known, reading);
        self.kind = match result {
            PlaybackRestore::Restored => StreamKind::Returned,
            PlaybackRestore::AlreadyAudible if known => StreamKind::Returned,
            PlaybackRestore::AlreadyAudible => StreamKind::WasAudible,
            PlaybackRestore::Pending => StreamKind::Owned,
            PlaybackRestore::Unavailable => self.kind,
        };
        result == PlaybackRestore::Restored
    }

    fn keep_after_disconnect(&mut self, keep_independent: bool) -> bool {
        if self.source.is_original() {
            self.source = StreamSource::DisplacedOriginal;
        }
        self.kind = match self.kind {
            StreamKind::AudibleCandidate => StreamKind::WasAudible,
            StreamKind::Owned if self.source.is_original() => StreamKind::MissingOriginal,
            kind if kind.occupies_slot() => StreamKind::Previous,
            kind => kind,
        };
        let keep = self.kind.was_missing() || keep_independent;
        if keep && self.instance.is_some() {
            // 같은 인스턴스가 다시 보이면 ID로 확인할 수 있어 이전 핸들은 여기서 해제
            self.control = None;
        }
        keep
    }

    pub(super) fn matches(&self, session: &OwnedSession) -> bool {
        self.has_handle(session.record.token)
            || (session.record.instance.is_some() && self.instance == session.record.instance)
    }
}

// 두 핸들이 뒤늦게 같은 세션으로 확인되면 실제로 음소거하거나 복구한 기록이 우선
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum StreamKind {
    Candidate,
    AudibleCandidate,
    WasAudible,
    Independent,
    Previous,
    MissingOriginal,
    // 사용자가 끈 세션과 첫 조회에 실패해 앱이 음소거하지 않은 기존 세션
    PreservedMute,
    Owned,
    Returned,
}

impl StreamKind {
    pub(super) fn occupies_slot(self) -> bool {
        matches!(self, Self::Owned | Self::Returned)
    }

    pub(super) fn was_missing(self) -> bool {
        matches!(self, Self::Previous | Self::MissingOriginal)
    }
}

#[derive(Default)]
pub(super) struct ScanTally {
    pub(super) originals: usize,
    pub(super) replacements: usize,
    pub(super) returned: usize,
    pub(super) missing_originals: usize,
    pub(super) remuted: usize,
    pub(super) remuted_others: usize,
    pub(super) lost_replacements: usize,
    pub(super) lost_returns: usize,
}

impl PlaybackStream {
    pub(super) fn finish_observation(
        &mut self,
        phase: PlaybackPhase,
        process_tracked: bool,
        tally: &mut ScanTally,
    ) -> bool {
        tally.returned += usize::from(self.kind == StreamKind::Returned);
        tally.missing_originals += usize::from(self.previous_original());
        // 대체 세션이 먼저 풀렸어도, 직접 끄고 아직 풀지 못한 원본은 돌아오면 해제
        if self.kind == StreamKind::MissingOriginal && self.observed.present() {
            self.kind = StreamKind::Owned;
        }
        let disconnected = !self.kind.was_missing()
            && self
                .control
                .as_ref()
                .is_some_and(|control| match self.observed {
                    Observation::OutputRemoved => true,
                    Observation::Missing => self.expired(control),
                    _ => false,
                });
        // 장치가 끊겨도 기존 핸들이 응답하면 사용자가 마지막에 다시 끈 소리를 확인할 수 있음
        if self.kind == StreamKind::Returned
            && phase.in_foreground()
            && let Some(control) = &self.control
            && control.muted() == Ok(true)
            && (self.observed != Observation::Unverified || !self.expired(control))
        {
            let _ = self.checks.muted.set(Ok(true));
            self.kind = StreamKind::PreservedMute;
            tally.remuted += 1;
            tally.remuted_others += usize::from(self.source != StreamSource::ContinuousOriginal);
            if self.source == StreamSource::ContinuedReplacement {
                self.source = StreamSource::Other;
            }
        }
        if !disconnected {
            tally.originals += usize::from(self.occupies_original_slot());
            tally.replacements +=
                usize::from(!self.source.is_original() && self.kind.occupies_slot());
            return true;
        }
        if self.kind == StreamKind::Returned && self.source == StreamSource::DisplacedOriginal {
            tally.lost_returns += 1;
        } else if !self.source.is_original()
            && (self.kind == StreamKind::Returned || self.uses_replacement_slot())
        {
            tally.lost_replacements += 1;
            self.source = StreamSource::Other;
        }
        let keep_independent = if self.observed == Observation::OutputRemoved {
            phase != PlaybackPhase::Observing || process_tracked
        } else {
            self.instance.is_some()
                && (phase.in_foreground() || self.kind == StreamKind::PreservedMute)
        };
        self.keep_after_disconnect(keep_independent)
    }

    pub(super) fn replacement_order(&self) -> impl Ord + '_ {
        let active = self.observed == Observation::Active;
        (
            std::cmp::Reverse((self.kind, active)),
            &self.instance,
            &self.output,
            self.control.as_ref().map(SessionControl::identity_token),
        )
    }

    pub(super) fn uses_replacement_slot(&self) -> bool {
        self.source == StreamSource::ContinuedReplacement && self.kind.occupies_slot()
    }

    pub(super) fn occupies_original_slot(&self) -> bool {
        self.source.is_original() && self.kind.occupies_slot()
    }

    pub(super) fn source_priority(&self) -> (bool, StreamSource) {
        let claimed = self.occupies_original_slot()
            || self.uses_replacement_slot()
            || self.kind == StreamKind::MissingOriginal;
        (claimed, self.source)
    }
}
