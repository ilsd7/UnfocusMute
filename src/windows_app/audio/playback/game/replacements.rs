use super::unidentified::HeldSlots;
use super::{
    GamePlayback, Observation, PlaybackPhase, RestoreBlock, RestoreStream, ScanTally, StreamKind,
    StreamSource,
};
use crate::engine::MutePlanner;

#[derive(Default)]
pub(super) struct Replacements {
    manual_mutes: usize,
    covered_originals: usize,
    pub(super) missing: usize,
    overlap: usize,
    checking_id: bool,
}

impl Replacements {
    fn account_for_remutes(&mut self, tally: &ScanTally, limit: usize) {
        // 원본이 돌아오면 아직 채우지 못한 자리부터 줄이고, 이미 풀어 준 대체 세션의 몫은 남겨 둠
        self.covered_originals = self.covered_originals.min(tally.missing_originals);
        let waiting = tally.missing_originals - self.covered_originals;
        // 원본과 대체 세션이 겹칠 때는 한쪽을 직접 꺼도 다른 쪽의 복구 몫은 남겨 둠
        let surplus = (tally.returned + waiting + self.missing).saturating_sub(limit);
        let shared = tally.remuted_others.min(surplus);
        self.overlap = self.overlap.saturating_sub(tally.lost_returns + shared);
        self.manual_mutes += (tally.remuted - shared).min(limit);
    }

    fn slot_for(
        &self,
        previous: Option<StreamSource>,
        free: usize,
        held: HeldSlots,
    ) -> Option<StreamSource> {
        let originals = free.saturating_sub(self.missing);
        match previous {
            Some(source) if source.is_original() => (originals != 0).then_some(source),
            Some(_) if self.missing != 0 => Some(StreamSource::ContinuedReplacement),
            _ => held.open_slot(originals, self.missing),
        }
    }

    pub(super) fn returning_slot(&self, source: StreamSource, free: usize) -> Option<StreamSource> {
        self.slot_for(Some(source), free, HeldSlots::default())
    }

    pub(super) fn occupy(&mut self, source: &mut StreamSource, slot: StreamSource, free: usize) {
        self.covered_originals += usize::from(free != 0 && !source.is_original());
        self.missing -= usize::from(slot == StreamSource::ContinuedReplacement);
        *source = slot;
    }
}

impl GamePlayback {
    pub(super) fn finish_replacements(&mut self, occupied: usize) -> bool {
        let limit = self.replacement_limit();
        if occupied < limit {
            return false;
        }
        let mut pending = false;
        // 장치를 되돌리면 원래 세션이 다시 나타날 수 있어 UnfocusMute가 음소거한 원본은 이번 복귀가 끝날 때까지 기억
        self.streams.retain(|s| {
            pending |= s.control.is_some() && s.kind == StreamKind::Owned;
            s.kind != StreamKind::Previous
                || (limit != 0 && (s.source.is_original() || self.replacements.missing != 0))
        });
        !pending
    }

    pub(super) fn replacement_limit(&self) -> usize {
        self.sources.saturating_sub(self.replacements.manual_mutes)
    }

    fn restore_known(
        &mut self,
        tally: ScanTally,
        restore: &mut RestoreStream<'_>,
    ) -> (usize, usize) {
        self.replacements
            .account_for_remutes(&tally, self.replacement_limit());
        let limit = self.replacement_limit();
        self.replacements.missing = (self.replacements.missing + tally.lost_replacements)
            .min(limit.saturating_sub(tally.replacements));

        let occupied =
            tally.originals.saturating_sub(self.replacements.overlap) + tally.replacements;
        let open = limit.saturating_sub(occupied + self.replacements.missing);
        let mut audible = 0usize;
        let mut unknown = 0;
        let mut remuted = 0;
        for s in &mut self.streams {
            if !s.observed.present() {
                continue;
            }
            if s.kind == StreamKind::Owned {
                s.restore(&self.name, restore, true, None);
            } else if s.previous_original() {
                // 이미 풀어 준 원본이 다시 꺼져 있으면 사용자가 끈 것으로 봄
                let Some(control) = &s.control else { continue };
                match control.muted() {
                    Ok(true) => {
                        s.kind = StreamKind::PreservedMute;
                        remuted += 1;
                    }
                    Ok(false) if open != 0 => {
                        s.kind = StreamKind::Returned;
                        audible += 1;
                    }
                    Ok(false) => s.kind = StreamKind::WasAudible,
                    Err(_) => unknown += 1,
                }
            }
        }
        // 여럿이 함께 돌아오면 어느 원본을 대신했는지 정하지 않고 다음 조회에서도 겹치는 수만큼만 제외
        self.replacements.overlap += audible.saturating_sub(open);
        (occupied + open.min(audible + unknown), remuted)
    }

    pub(super) fn finish_return(
        &mut self,
        tally: ScanTally,
        planner: &MutePlanner<'_>,
        incomplete_ids: bool,
        restore: &mut RestoreStream<'_>,
    ) -> Option<RestoreBlock> {
        let mut blocked = None;
        let (mut occupied, remuted) = self.restore_known(tally, restore);
        let free = self.replacement_limit().saturating_sub(occupied);
        let needs_slot = free != 0 || self.replacements.missing != 0;
        if needs_slot {
            self.streams
                .sort_unstable_by(|a, b| a.replacement_order().cmp(&b.replacement_order()));
        }
        let mut readings = Default::default();
        let mut held = HeldSlots::default();
        if incomplete_ids {
            readings = self.read_candidate_volumes(free);
            if needs_slot {
                held = self.held_slots();
            }
        }
        // 열거 순서에 따라 복구할 개수가 달라지지 않도록 이미 들리는 원본과 ID 확인을 기다리는 핸들부터 반영
        let unfilled = free.saturating_sub(self.replacements.missing + held.originals);
        self.replacements.manual_mutes += remuted.min(unfilled);
        let mut limit = self.replacement_limit();
        let releasing = planner.targets.is_empty();
        let check_id = incomplete_ids
            && !releasing
            && !self.replacements.checking_id
            && planner.foreground.matches(&self.name, self.pid);
        for i in 0..self.streams.len() {
            let reading = readings
                .pop_front_if(|(index, _)| *index == i)
                .map(|(_, value)| value);
            let s = &self.streams[i];
            if !s.can_replace() {
                continue;
            }
            let free = limit.saturating_sub(occupied);
            let returning = s.kind == StreamKind::Previous;
            let slot = self
                .replacements
                .slot_for(returning.then_some(s.source), free, held)
                .filter(|_| releasing || returning || s.observed == Observation::Active);
            if slot.is_some() && incomplete_ids && !returning {
                if let Some(reason) = self.manual_mute_conflict(s) {
                    blocked = Some(reason);
                    continue;
                }
                // 이미 풀어 준 원본이 같은 출력에 다시 나타났을 수 있어 해제를 한 차례 미룸
                if check_id && free != 0 && self.may_be_original(s) {
                    self.replacements.checking_id = true;
                    limit -= 1;
                    continue;
                }
            }
            let s = &mut self.streams[i];
            let Some(control) = &s.control else { continue };
            // 대체 세션은 다시 연결되면 복구를 이어 가고, 처음 보는 후보는 재생을 시작할 때까지 대기
            if let Some(slot) = slot {
                let restored = s.restore(&self.name, restore, returning, reading);
                if s.kind.occupies_slot() {
                    self.replacements.occupy(&mut s.source, slot, free);
                    occupied += 1;
                }
                if restored && !readings.is_empty() {
                    // 같은 세션의 다른 핸들이라면 방금 음소거를 풀면서 그쪽의 값도 바뀌었을 수 있음
                    let restored = &self.streams[i];
                    readings.retain(|(j, value)| {
                        value.is_err() || !restored.could_alias(&self.streams[*j])
                    });
                }
            } else if reading.is_none() && control.muted() == Ok(false) {
                s.kind = StreamKind::WasAudible;
            }
        }
        if self.finish_replacements(occupied) {
            self.replacements.checking_id = false;
            self.restore_failed = false;
            self.phase = PlaybackPhase::Audible;
            None
        } else {
            self.phase = PlaybackPhase::Returning;
            blocked.filter(|_| releasing || planner.foreground.matches(&self.name, self.pid))
        }
    }
}
