use super::{GamePlayback, Observation, PlaybackStream, RestoreBlock, StreamKind, StreamSource};
use crate::windows_app::audio::session::VolumeReading;
use std::collections::VecDeque;
use std::convert::identity;

impl GamePlayback {
    pub(super) fn remember_separate_outputs(&mut self) {
        let mut sources = Vec::new();
        let mut unknowns = Vec::new();
        for s in &mut self.streams {
            if s.may_be_returning() {
                unknowns.push(s);
            } else if s.source.is_original() || s.kind.occupies_slot() || s.kind.was_missing() {
                sources.push(s);
            }
        }
        for source in sources {
            source
                .separate_handles
                .retain(|key| unknowns.iter().any(|s| s.key == *key));
            // 서로 다른 출력에서 함께 확인한 핸들은 전면 복귀 전후 모두 별개
            for s in &unknowns {
                if (source.instance.is_none() || s.instance.is_none()) && source.seen_apart(s) {
                    source.note_separate_handle(s.key);
                }
            }
        }
    }

    pub(super) fn read_candidate_volumes(
        &mut self,
        free: usize,
    ) -> VecDeque<(usize, VolumeReading)> {
        let covered: Vec<_> = self
            .streams
            .iter()
            .filter(|s| {
                s.kind.was_missing() && self.replacements.returning_slot(s.source, free).is_none()
            })
            .map(|s| s.key)
            .collect();
        let mut readings = VecDeque::new();
        for (i, s) in self.streams.iter_mut().enumerate() {
            if !s.observed.present()
                || !s.may_be_returning()
                || s.kind == StreamKind::AudibleCandidate
            {
                continue;
            }
            let Some(control) = &s.control else { continue };
            let read = || control.read_volume(identity);
            // 실패한 조회만 다시 시도하고, 성공한 값은 해제할 때도 그대로 사용
            match read().or_else(|_| read()) {
                Ok((_, false)) => {
                    s.covered_at_arrival.clone_from(&covered);
                    s.kind = StreamKind::AudibleCandidate;
                }
                reading if s.kind == StreamKind::Candidate => readings.push_back((i, reading)),
                _ => {}
            }
        }
        readings
    }

    // 생성 알림과 목록에서 같은 세션이 서로 다른 핸들로 들어올 수 있음
    // 기존 세션과 구별할 수 없으면 사용자가 끈 소리일 수 있어 해제 보류
    pub(super) fn manual_mute_conflict(&self, candidate: &PlaybackStream) -> Option<RestoreBlock> {
        self.streams
            .iter()
            .filter(|s| s.kind == StreamKind::PreservedMute && candidate.could_alias(s))
            .find_map(|s| s.prior_mute_on(&candidate.output))
    }

    pub(super) fn may_be_original(&self, candidate: &PlaybackStream) -> bool {
        candidate.instance.is_none()
            && candidate.observed == Observation::Active
            && self.streams.iter().any(|s| {
                s.previous_original() && s.output == candidate.output && s.could_alias(candidate)
            })
    }

    pub(super) fn held_slots(&self) -> HeldSlots {
        let audible = self
            .streams
            .iter()
            .filter(|s| s.kind == StreamKind::AudibleCandidate);
        if audible.clone().next().is_none() {
            return HeldSlots::default();
        }
        let mut missing = Vec::new();
        let mut confirmed = 0;
        for s in self.streams.iter().filter(|s| s.source.is_original()) {
            if s.observed.confirmed() {
                confirmed += 1;
            } else if s.kind.was_missing() {
                missing.push(MissingStream::new(s));
            }
        }
        let split = missing.len();
        let originals = matched_count(audible.clone(), &mut missing)
            .min(self.sources.saturating_sub(confirmed));
        if self.replacements.missing != 0 {
            missing.extend(
                self.streams
                    .iter()
                    .filter(|s| {
                        !s.source.is_original()
                            && s.kind == StreamKind::Previous
                            && !s.observed.confirmed()
                    })
                    .map(MissingStream::new),
            );
        }
        let replacements = matched_count(audible.clone(), &mut missing[split..]);
        let total = if originals != 0 && replacements != 0 {
            for slot in &mut missing {
                slot.held_by = None;
                slot.last_search = 0;
            }
            matched_count(audible, &mut missing)
        } else {
            originals + replacements
        };
        HeldSlots {
            originals,
            replacements,
            total,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct HeldSlots {
    pub(super) originals: usize,
    replacements: usize,
    total: usize,
}

impl HeldSlots {
    pub(super) fn open_slot(self, originals: usize, replacements: usize) -> Option<StreamSource> {
        if replacements > self.replacements {
            Some(StreamSource::ContinuedReplacement)
        } else if originals > self.originals {
            Some(StreamSource::Other)
        } else {
            // 같은 핸들이 원본일 수도, 대체 세션일 수도 있지만 두 자리를 모두 차지하지는 않음
            (originals + replacements > self.total).then_some(StreamSource::ContinuedReplacement)
        }
    }
}

struct MissingStream<'a> {
    stream: &'a PlaybackStream,
    held_by: Option<&'a PlaybackStream>,
    last_search: usize,
}

impl<'a> MissingStream<'a> {
    fn new(stream: &'a PlaybackStream) -> Self {
        Self {
            stream,
            held_by: None,
            last_search: 0,
        }
    }
}

fn matched_count<'a>(
    audible: impl Iterator<Item = &'a PlaybackStream>,
    missing: &mut [MissingStream<'a>],
) -> usize {
    let capacity = missing.len();
    audible
        .enumerate()
        .filter(|(i, handle)| reserve(handle, i + 1, missing))
        .take(capacity)
        .count()
}

// 어느 핸들을 먼저 보더라도 보류할 개수가 같도록 짝을 다시 맞춰 봄. 짝은 이번 조회에서만 사용
fn reserve<'a>(
    handle: &'a PlaybackStream,
    search: usize,
    missing: &mut [MissingStream<'a>],
) -> bool {
    for i in 0..missing.len() {
        let slot = &mut missing[i];
        if slot.last_search == search
            || !slot.stream.could_alias(handle)
            || handle.covered_at_arrival.contains(&slot.stream.key)
        {
            continue;
        }
        slot.last_search = search;
        if slot
            .held_by
            .is_none_or(|other| reserve(other, search, missing))
        {
            missing[i].held_by = Some(handle);
            return true;
        }
    }
    false
}
