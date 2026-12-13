use super::StreamKind::*;
use super::{
    GamePlayback, Observation, PlaybackStream, RestoreBlock, SessionControl, StreamSource,
};
use crate::windows_app::audio::session::VolumeReading;
use std::collections::VecDeque;
use std::convert::identity;

impl GamePlayback {
    pub(super) fn reconcile_instance_ids(&mut self) {
        for i in (0..self.streams.len()).rev() {
            let stream = &mut self.streams[i];
            if stream.instance.is_some() {
                continue;
            }
            let Some(id) = stream
                .control
                .as_ref()
                .and_then(SessionControl::instance_id)
            else {
                continue;
            };
            let Some(j) = self.find_instance(&id) else {
                self.streams[i].instance = Some(id);
                continue;
            };
            let alias = self.streams.remove(i);
            let j = j - usize::from(i < j);
            let same = &self.streams[j];
            let mut merged = same.kind.max(alias.kind);
            let claimed = usize::from(same.uses_replacement_slot())
                + usize::from(alias.uses_replacement_slot());
            let mut source = same.source_priority().max(alias.source_priority()).1;
            if merged.was_missing()
                && [same.kind, alias.kind]
                    .iter()
                    .any(|k| matches!(k, AudibleCandidate | WasAudible))
            {
                // 새 핸들에서 이미 음소거가 풀린 걸 확인했으므로 여기서는 복구된 세션 수에 포함할지만 결정
                let occupied = self
                    .streams
                    .iter()
                    .filter(|s| s.kind.occupies_slot())
                    .count();
                let free = self.replacement_limit().saturating_sub(occupied);
                merged = if !alias.covered(same)
                    && !same.covered(&alias)
                    && let Some(slot) = self.replacements.returning_slot(source, free)
                {
                    self.replacements.occupy(&mut source, slot, free);
                    Returned
                } else {
                    WasAudible
                };
            }
            let same = &mut self.streams[j];
            if same.occupies_original_slot() && alias.occupies_original_slot() {
                self.sources = self.sources.saturating_sub(1);
            }
            same.kind = merged;
            same.source = source;
            self.replacements.missing +=
                claimed.saturating_sub(usize::from(same.uses_replacement_slot()));
            if let Some(mut other) = alias.links {
                if let Some(links) = &mut same.links {
                    links.separate_handles.append(&mut other.separate_handles);
                    links
                        .covered_at_arrival
                        .append(&mut other.covered_at_arrival);
                } else {
                    same.links = Some(other);
                }
            }
            if same.control.is_none() || (alias.observed.present() && !same.observed.present()) {
                same.control = alias.control;
                same.output = alias.output;
                same.observed = alias.observed;
                same.checks = alias.checks;
            }
            let key = same.key;
            for s in self.streams.iter_mut().filter_map(|s| s.links.as_mut()) {
                for keys in [&mut s.separate_handles, &mut s.covered_at_arrival] {
                    for other in keys.iter_mut().filter(|k| **k == alias.key) {
                        *other = key;
                    }
                    keys.sort_unstable();
                    keys.dedup();
                }
            }
        }
    }

    pub(super) fn remember_separate_outputs(&mut self) {
        for i in 0..self.streams.len() {
            let (before, rest) = self.streams.split_at_mut(i);
            let (source, after) = rest.split_first_mut().unwrap();
            if source.may_be_returning()
                || !(source.source.is_original()
                    || source.kind.occupies_slot()
                    || source.kind.was_missing())
            {
                continue;
            }
            let others = before
                .iter()
                .chain(after.iter())
                .filter(|s| s.may_be_returning());
            if let Some(links) = &mut source.links {
                links
                    .separate_handles
                    .retain(|key| others.clone().any(|s| s.key == *key));
            }
            // 서로 다른 출력에서 함께 확인한 핸들은 전면 복귀 전후 모두 별개
            for s in others {
                if (source.instance.is_none() || s.instance.is_none()) && source.seen_apart(s) {
                    let separate = &mut source.links.get_or_insert_default().separate_handles;
                    if !separate.contains(&s.key) {
                        separate.push(s.key);
                    }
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
            if !s.observed.present() || !s.may_be_returning() || s.kind == AudibleCandidate {
                continue;
            }
            let Some(control) = &s.control else { continue };
            let read = || control.read_volume(identity);
            // 실패한 조회만 다시 시도하고, 성공한 값은 해제할 때도 그대로 사용
            match read().or_else(|_| read()) {
                Ok((_, false)) => {
                    if !covered.is_empty() || s.links.is_some() {
                        s.links
                            .get_or_insert_default()
                            .covered_at_arrival
                            .clone_from(&covered);
                    }
                    s.kind = AudibleCandidate;
                }
                reading if s.kind == Candidate => readings.push_back((i, reading)),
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
            .filter(|s| s.kind == PreservedMute && candidate.could_alias(s))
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
        let audible = self.streams.iter().filter(|s| s.kind == AudibleCandidate);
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
                        !s.source.is_original() && s.kind == Previous && !s.observed.confirmed()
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
            || handle.covered(slot.stream)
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
