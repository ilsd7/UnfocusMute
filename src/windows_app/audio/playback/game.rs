mod stream;
mod unidentified;
use super::{OwnedSession, PlaybackMode, PlaybackRestore, RestoreStream, SessionControl};
use crate::engine::{Foreground, MutePlanner};
use crate::windows_app::process::ProcessLifetime;
use std::rc::Rc;
use stream::{Observation, PlaybackStream, ScanTally, StreamKind, StreamSource};
use unidentified::HeldSlots;

// 장치 전환, 앱 재실행, Windows 재부팅 뒤에는 같은 소리도 세션 인스턴스 ID가 달라질 수 있음
// 모든 세션의 이력을 추적해도 어느 세션이 이전 소리를 이어받았는지 확실히 알 수 없어
// 구현과 유지 비용에 비해 실익이 작다고 판단
//
// 전면 복귀 시 지금 쓰는 장치에서 소리가 나는 쪽을 우선하되,
// 사용자가 직접 끈 소리도 가능한 한 유지하려고 UnfocusMute가 음소거했던 세션 중
// 사라진 수만큼만 다른 세션의 음소거를 해제
// 원본과 대체 세션을 일대일로 짝짓지 않고, 대신 풀어 준 세션이 사라지면 다음 후보를 찾음
//
// 이 과정에서 사용자가 따로 끈 소리까지 풀릴 수 있지만,
// 장치를 바꾼 뒤에도 앱의 소리가 계속 들리지 않는 것보다 이쪽이 낫다고 봄
#[derive(Default)]
pub(in crate::windows_app::audio) struct GamePlayback {
    pub(super) name: String,
    pub(super) pid: u32,
    pub(super) process: Option<Rc<ProcessLifetime>>,
    pub(super) phase: PlaybackPhase,
    pub(super) restore_failed: bool,
    sources: usize,
    manual_mutes: usize,
    replacements: Replacements,
    streams: Vec<PlaybackStream>,
    next_stream_key: usize,
}

#[derive(Default)]
struct Replacements {
    covered_originals: usize,
    missing: usize,
    overlap: usize,
    checking_id: bool,
}

impl Replacements {
    fn account_for_remutes(&mut self, tally: &ScanTally, limit: usize) -> usize {
        // 원본이 돌아오면 아직 채우지 못한 자리부터 줄이고, 이미 풀어 준 대체 세션의 몫은 남겨 둠
        self.covered_originals = self.covered_originals.min(tally.missing_originals);
        let waiting = tally.missing_originals - self.covered_originals;
        // 원본과 대체 세션이 겹칠 때는 한쪽을 직접 꺼도 다른 쪽의 복구 몫은 남겨 둠
        let surplus = (tally.returned + waiting + self.missing).saturating_sub(limit);
        let shared = tally.remuted_others.min(surplus);
        self.overlap = self.overlap.saturating_sub(tally.lost_returns + shared);
        (tally.remuted - shared).min(limit)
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

    fn returning_slot(&self, source: StreamSource, free: usize) -> Option<StreamSource> {
        self.slot_for(Some(source), free, HeldSlots::default())
    }

    fn occupy(&mut self, source: &mut StreamSource, slot: StreamSource, free: usize) {
        self.covered_originals += usize::from(free != 0 && !source.is_original());
        self.missing -= usize::from(slot == StreamSource::ContinuedReplacement);
        *source = slot;
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum PlaybackPhase {
    #[default]
    Observing,
    Background,
    Returning,
    Audible,
}

impl PlaybackPhase {
    pub(super) fn awaits_restore(self) -> bool {
        matches!(self, Self::Background | Self::Returning)
    }

    pub(super) fn in_foreground(self) -> bool {
        matches!(self, Self::Returning | Self::Audible)
    }
}

impl GamePlayback {
    pub(in crate::windows_app::audio) fn record_existing_mute(&mut self, token: usize) {
        let Some(i) = self.find_token(token) else {
            return;
        };
        let kind = &mut self.streams[i].kind;
        // 전면에서 이미 본 세션은 장치를 바꾼 뒤에야 음소거를 확인해도 사용자가 끈 것으로 봄
        // 처음부터 꺼져 있던 세션을 조회 순서와 무관하게 구별하려고 sources는 조회가 끝난 뒤에 갱신
        if *kind == StreamKind::Independent || (*kind == StreamKind::Candidate && self.sources == 0)
        {
            *kind = StreamKind::UserMuted;
        }
    }

    pub(in crate::windows_app::audio) fn is_user_muted(
        &mut self,
        control: &SessionControl,
    ) -> bool {
        if !self.streams.iter().any(|s| s.kind == StreamKind::UserMuted) {
            return false;
        }
        self.find_token(control.identity_token())
            .or_else(|| {
                let id = control.instance_id()?;
                // 수동 음소거를 확인할 때는 기존 핸들의 ID를 못 읽었을 수 있음
                self.reconcile_instance_ids();
                self.find_instance(&id)
            })
            .is_some_and(|i| self.streams[i].kind == StreamKind::UserMuted)
    }

    pub(super) fn new(name: &str, pid: u32) -> Self {
        Self {
            name: name.to_owned(),
            pid,
            process: ProcessLifetime::open(pid).ok().map(Rc::new),
            ..Self::default()
        }
    }

    pub(super) fn process_name(&self, pid: u32) -> Option<&str> {
        (self.pid == pid && self.process.is_some()).then_some(self.name.as_str())
    }

    pub(super) fn begin_scan(
        &mut self,
        planner: &MutePlanner<'_>,
        lost_output: &impl Fn(&str, u64) -> bool,
    ) -> bool {
        if self
            .process
            .as_deref()
            .is_some_and(ProcessLifetime::has_exited)
        {
            return false;
        }
        self.advance_focus(planner.foreground, planner.targets.is_empty());
        for stream in &mut self.streams {
            if let Some(control) = &stream.control {
                stream.observed = if lost_output(&stream.output, control.output_generation) {
                    Observation::OutputRemoved
                } else {
                    Observation::Missing
                };
            }
        }
        true
    }

    pub(in crate::windows_app::audio) fn observe(
        &mut self,
        control: &SessionControl,
        output: &str,
        mode: PlaybackMode,
        active: Option<bool>,
    ) -> Option<&str> {
        if self.phase == PlaybackPhase::Observing {
            match mode {
                PlaybackMode::Foreground => return self.remember_independent(control, output),
                PlaybackMode::Background => self.phase = PlaybackPhase::Background,
                PlaybackMode::Restore | PlaybackMode::UnknownFocus => return None,
            }
        }
        let stream = self.stream(control, output);
        stream.observed = match active {
            Some(true) => Observation::Active,
            Some(false) => Observation::Idle,
            None => Observation::StateUnknown,
        };
        stream.instance.as_deref()
    }

    pub(in crate::windows_app::audio) fn record_mute_state(
        &mut self,
        session: &OwnedSession,
        muted: bool,
    ) {
        if muted {
            self.phase = PlaybackPhase::Background;
            if self.process.is_none() {
                self.process.clone_from(&session.process);
            }
        }
        let s = match self.streams.iter().position(|s| s.matches(session)) {
            Some(i) => &mut self.streams[i],
            None if muted => self.stream(&session.record.control, &session.output),
            None => return,
        };
        if muted {
            s.kind = StreamKind::Owned;
            s.source = StreamSource::ContinuousOriginal;
        } else if s.kind == StreamKind::Owned {
            s.kind = StreamKind::Returned;
        }
    }

    pub(in crate::windows_app::audio) fn lost_mute(&mut self, session: &OwnedSession) {
        if let Some(s) = self.streams.iter_mut().find(|s| s.matches(session))
            && s.kind == StreamKind::Owned
        {
            s.kind = StreamKind::Independent;
            self.sources = self.sources.saturating_sub(1);
        }
    }

    pub(super) fn mark_unverified_outputs(&mut self, unverified: &impl Fn(&str) -> bool) {
        for s in &mut self.streams {
            // 원래 출력을 확인하지 못했으면 같은 세션의 새 핸들이 목록에서 빠졌을 수 있음
            if s.control.is_some() && s.observed == Observation::Missing && unverified(&s.output) {
                s.observed = Observation::Unverified;
            }
        }
    }

    pub(super) fn advance_focus(&mut self, window: Foreground<'_>, releasing: bool) -> bool {
        let foreground = window.matches(&self.name, self.pid);
        // PID가 달라도 같은 앱의 창일 수 있어 파일명을 확인한 경우에만 이탈로 판단
        let left_game = !foreground && window.name.is_some();
        match self.phase {
            PlaybackPhase::Background if foreground || releasing => {
                self.phase = PlaybackPhase::Returning;
            }
            PlaybackPhase::Returning if left_game && !releasing => {
                return self.reset_tracking(true);
            }
            PlaybackPhase::Audible if releasing || left_game => {
                return self.keep_independent_streams();
            }
            _ => {}
        }
        true
    }

    fn find_instance(&self, id: &str) -> Option<usize> {
        self.streams
            .iter()
            .position(|stream| stream.instance.as_deref() == Some(id))
    }

    pub(in crate::windows_app::audio) fn owns_handle(&self, token: usize) -> bool {
        self.find_token(token)
            .is_some_and(|i| self.streams[i].kind == StreamKind::Owned)
    }

    fn find_token(&self, token: usize) -> Option<usize> {
        self.streams.iter().position(|s| s.has_handle(token))
    }

    fn stream(&mut self, control: &SessionControl, output: &str) -> &mut PlaybackStream {
        let token = control.identity_token();
        let exact = self.find_token(token);
        let instance = exact.is_none().then(|| control.instance_id()).flatten();
        if let Some(i) = exact.or_else(|| self.find_instance(instance.as_deref()?)) {
            let stream = &mut self.streams[i];
            if exact.is_some() && control.alternate.is_none() {
                let current = stream.control.as_mut().unwrap();
                current.output_generation = control.output_generation;
                current.alternate = None;
            } else {
                stream.control = Some(control.clone());
            }
            if stream.output != output {
                output.clone_into(&mut stream.output);
            }
            return stream;
        }
        let key = self.next_stream_key;
        self.next_stream_key += 1;
        self.streams.push_mut(PlaybackStream {
            control: Some(control.clone()),
            key,
            instance,
            output: output.to_owned(),
            kind: StreamKind::Candidate,
            source: StreamSource::Other,
            observed: Observation::Missing,
            separate_handles: Vec::new(),
            covered_at_arrival: Vec::new(),
        })
    }

    pub(in crate::windows_app::audio) fn remember_independent(
        &mut self,
        control: &SessionControl,
        output: &str,
    ) -> Option<&str> {
        let stream = self.stream(control, output);
        if stream.kind != StreamKind::UserMuted {
            stream.kind = StreamKind::Independent;
        }
        stream.observed = Observation::Idle;
        stream.instance.as_deref()
    }

    fn reconcile_instance_ids(&mut self) {
        for i in (0..self.streams.len()).rev() {
            if self.streams[i].instance.is_some() {
                continue;
            }
            let Some(id) = self.streams[i]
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
            let mut alias = self.streams.remove(i);
            let j = j - usize::from(i < j);
            let same = &self.streams[j];
            let mut merged = same.kind.max(alias.kind);
            let claimed = usize::from(same.uses_replacement_slot())
                + usize::from(alias.uses_replacement_slot());
            let mut source = same.source_priority().max(alias.source_priority()).1;
            if merged.was_missing()
                && [same.kind, alias.kind]
                    .iter()
                    .any(|k| matches!(k, StreamKind::AudibleCandidate | StreamKind::WasAudible))
            {
                // 새 핸들에서 이미 음소거가 풀린 걸 확인했으므로 여기서는 복구된 세션 수에 포함할지만 결정
                let occupied = self
                    .streams
                    .iter()
                    .filter(|s| s.kind.occupies_slot())
                    .count();
                let free = self.replacement_limit().saturating_sub(occupied);
                merged = if !alias.covered_at_arrival.contains(&same.key)
                    && !same.covered_at_arrival.contains(&alias.key)
                    && let Some(slot) = self.replacements.returning_slot(source, free)
                {
                    self.replacements.occupy(&mut source, slot, free);
                    StreamKind::Returned
                } else {
                    StreamKind::WasAudible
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
            same.separate_handles.append(&mut alias.separate_handles);
            same.covered_at_arrival
                .append(&mut alias.covered_at_arrival);
            if same.control.is_none() || (alias.observed.present() && !same.observed.present()) {
                same.control = alias.control;
                same.output = alias.output;
                same.observed = alias.observed;
            }
            let key = same.key;
            for s in &mut self.streams {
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

    pub(super) fn keep_independent_streams(&mut self) -> bool {
        self.reset_tracking(false)
    }

    fn reset_tracking(&mut self, retry: bool) -> bool {
        self.phase = PlaybackPhase::Observing;
        self.manual_mutes = 0;
        self.replacements = Replacements::default();
        let pending = |s: &PlaybackStream| {
            s.kind == StreamKind::Owned
                || (self.restore_failed && s.kind == StreamKind::MissingOriginal)
        };
        // 창을 다시 벗어나면 아직 음소거를 풀지 못한 원본 수만 이어받음
        self.sources = if retry {
            self.streams
                .iter()
                .filter(|s| s.source.is_original() && pending(s))
                .count()
        } else {
            0
        };
        self.streams.retain_mut(|s| {
            s.separate_handles.clear();
            s.covered_at_arrival.clear();
            if retry && pending(s) {
                self.phase = PlaybackPhase::Background;
                return true;
            }
            if s.kind == StreamKind::Owned || s.kind.was_missing() {
                return false;
            }
            // 재생을 기다리던 후보를 수동 음소거로 보면 다음 복귀 때도 소리가 나지 않을 수 있음
            let waiting = s.kind == StreamKind::Candidate && self.sources != 0;
            if !waiting && s.kind != StreamKind::UserMuted {
                s.kind = StreamKind::Independent;
            }
            s.source = StreamSource::Other;
            s.control.is_some()
                || (self.process.is_some()
                    && (s.kind == StreamKind::UserMuted
                        || s.observed == Observation::OutputRemoved))
        });
        self.restore_failed &= self.phase == PlaybackPhase::Background;
        !self.streams.is_empty()
    }

    fn finish_replacements(&mut self, occupied: usize) -> bool {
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

    fn replacement_limit(&self) -> usize {
        self.sources.saturating_sub(self.manual_mutes)
    }

    pub(super) fn finish_scan(
        &mut self,
        planner: &MutePlanner<'_>,
        restore: &mut RestoreStream<'_>,
    ) -> bool {
        self.reconcile_instance_ids();
        let mut tally = ScanTally::default();
        let mut incomplete_ids = false;
        let mut expired_candidates = false;
        self.streams.retain_mut(|s| {
            let keep = s.finish_observation(self.phase, self.process.is_some(), &mut tally);
            incomplete_ids |= keep && s.instance.is_none();
            expired_candidates |= keep && s.is_expired_candidate();
            keep
        });
        if expired_candidates && !incomplete_ids {
            // ID 대조가 끝났으면 만료된 후보는 정리하고, 장치가 분리돼 잠시 안 보이는 세션은 남겨 둠
            self.streams.retain(|s| !s.is_expired_candidate());
        }
        if self.phase == PlaybackPhase::Observing {
            return !self.streams.is_empty();
        }
        self.sources = self.sources.max(tally.originals);
        if self.phase == PlaybackPhase::Background {
            if self.sources == 0 {
                return self.keep_independent_streams();
            }
            self.finish_replacements(tally.originals);
        } else {
            self.finish_return(tally, planner, incomplete_ids, restore);
        }
        if incomplete_ids {
            self.remember_separate_outputs();
        }
        true
    }

    fn restore_known(
        &mut self,
        tally: ScanTally,
        restore: &mut RestoreStream<'_>,
    ) -> (usize, usize) {
        self.manual_mutes += self
            .replacements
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
                        s.kind = StreamKind::UserMuted;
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

    fn finish_return(
        &mut self,
        tally: ScanTally,
        planner: &MutePlanner<'_>,
        incomplete_ids: bool,
        restore: &mut RestoreStream<'_>,
    ) {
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
        self.manual_mutes += remuted.min(unfilled);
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
            if !s.observed.present()
                || s.source.is_original()
                || !matches!(s.kind, StreamKind::Previous | StreamKind::Candidate)
            {
                continue;
            }
            let free = limit.saturating_sub(occupied);
            let returning = s.kind == StreamKind::Previous;
            let slot = self
                .replacements
                .slot_for(returning.then_some(s.source), free, held);
            if slot.is_some() && incomplete_ids && !returning {
                if self.may_be_user_muted(s) {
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
            if let Some(slot) = slot
                && (releasing || returning || s.observed == Observation::Active)
            {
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
        self.phase = if self.finish_replacements(occupied) {
            self.replacements.checking_id = false;
            self.restore_failed = false;
            PlaybackPhase::Audible
        } else {
            PlaybackPhase::Returning
        };
    }
}
