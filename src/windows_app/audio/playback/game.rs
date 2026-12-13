mod replacements;
mod stream;
mod unidentified;
use self::stream::StreamKind::*;
use super::SessionOwner;
use super::{OwnedSession, PlaybackMode, PlaybackRestore, Restore, RestoreBlock, SessionControl};
use crate::engine::{Foreground, MutePlanner};
use replacements::Replacements;
use std::rc::Rc;
use stream::{Observation, PlaybackStream, ScanTally, StreamKind, StreamSource};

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
    pub(super) owner: Rc<SessionOwner>,
    pub(super) phase: PlaybackPhase,
    pub(super) restore_failed: bool,
    sources: usize,
    replacements: Replacements,
    streams: Vec<PlaybackStream>,
    next_stream_key: usize,
    next_observation: usize,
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
    pub(in crate::windows_app::audio) fn preserve_existing_mute(&mut self, token: usize) {
        // 전면에서 이미 본 세션은 장치를 바꾼 뒤에야 음소거를 확인해도 사용자가 끈 것으로 봄
        if let Some(i) = self.find_token(token)
            && self.streams[i].kind == Independent
        {
            self.streams[i].kind = PreservedMute;
        }
    }

    pub(in crate::windows_app::audio) fn preserves_mute(
        &mut self,
        output: &str,
        control: &SessionControl,
    ) -> Result<bool, RestoreBlock> {
        if !self.streams.iter().any(|s| s.kind == PreservedMute) {
            return Ok(false);
        }
        // 수동 음소거를 확인할 때는 기존 핸들의 ID를 못 읽었을 수 있음
        self.reconcile_instance_ids();
        let known = self
            .find_token(control.identity_token())
            .map(|i| &self.streams[i]);
        if known.is_some_and(|s| s.kind == PreservedMute) {
            return Ok(true);
        }
        let known_id = known.and_then(|s| s.instance.as_deref());
        let fresh = known_id.is_none().then(|| control.instance_id()).flatten();
        let id = known_id.or(fresh.as_deref());
        let mut blocked = None;
        for s in self.streams.iter().filter(|s| s.kind == PreservedMute) {
            if let (Some(previous), Some(current)) = (s.instance.as_deref(), id) {
                if previous == current {
                    return Ok(true);
                }
            } else if blocked.is_none() {
                blocked = s.prior_mute_on(output);
            }
        }
        blocked.map_or(Ok(false), Err)
    }

    pub(super) fn new(name: &str, pid: u32) -> Self {
        Self {
            owner: SessionOwner::open(name, pid),
            ..Self::default()
        }
    }

    pub(super) fn process_name(&self, pid: u32) -> Option<&Rc<str>> {
        (self.owner.pid == pid && self.owner.lifetime.is_some()).then_some(&self.owner.name)
    }

    pub(super) fn begin_scan(
        &mut self,
        planner: &MutePlanner<'_>,
        lost_output: &impl Fn(&str, u64) -> bool,
    ) -> bool {
        if self.owner.exited() {
            return false;
        }
        self.advance_focus(planner.foreground, planner.targets.is_empty());
        self.next_observation = 0;
        for stream in &mut self.streams {
            stream.checks = Default::default();
            if let Some(control) = &stream.control {
                control.clear_failed_id();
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
    ) -> Option<&Rc<str>> {
        if self.phase == PlaybackPhase::Observing {
            match mode {
                PlaybackMode::Foreground => return self.remember_independent(control, output),
                PlaybackMode::Background => self.phase = PlaybackPhase::Background,
                PlaybackMode::Restore | PlaybackMode::UnknownFocus => return None,
            }
        }
        // 처음부터 꺼져 있던 세션을 조회 순서와 무관하게 구별하려고 sources는 조회가 끝난 뒤에 갱신
        // 첫 조회에서 음소거 상태를 읽지 못해도 이미 있던 세션은 나중에 생긴 대체 세션과 구별
        let before_first_mute = mode == PlaybackMode::Background && self.sources == 0;
        let stream = self.stream(control, output);
        if before_first_mute && stream.kind == Candidate {
            stream.kind = Independent;
        }
        stream.observed = match active {
            Some(true) => Observation::Active,
            Some(false) => Observation::Idle,
            None => Observation::StateUnknown,
        };
        stream.instance.as_ref()
    }

    pub(in crate::windows_app::audio) fn record_mute_state(
        &mut self,
        session: &OwnedSession,
        muted: bool,
    ) {
        if muted {
            self.phase = PlaybackPhase::Background;
            if self.owner.lifetime.is_none() {
                self.owner.clone_from(&session.owner);
            }
        }
        // 핸들의 ID를 못 읽은 사이 앞선 행에서 같은 인스턴스를 찾았을 수 있음
        let index = self
            .at_token(session.stream_index.get() as usize, session.record.token)
            .filter(|&i| session.record.instance == self.streams[i].instance)
            .or_else(|| self.streams.iter().position(|s| s.matches(session)));
        let s = match index {
            Some(i) => {
                session.stream_index.set(i as u32);
                &mut self.streams[i]
            }
            None if muted => self.stream(&session.record.control, &session.output),
            None => return,
        };
        if muted {
            s.kind = Owned;
            s.source = StreamSource::ContinuousOriginal;
        } else if s.kind == Owned {
            s.kind = Returned;
        }
    }

    pub(in crate::windows_app::audio) fn lost_mute(&mut self, session: &OwnedSession) {
        if let Some(s) = self.streams.iter_mut().find(|s| s.matches(session))
            && s.kind == Owned
        {
            s.kind = Independent;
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
        let foreground = window.matches(&self.owner.name, self.owner.pid);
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
            .is_some_and(|i| self.streams[i].kind == Owned)
    }

    // 캐시한 COM 식별자가 일치할 때만 앞선 항목의 재탐색을 생략
    fn at_token(&self, index: usize, token: usize) -> Option<usize> {
        self.streams
            .get(index)?
            .control
            .as_ref()?
            .known_token(token)
            .then_some(index)
    }

    fn find_token(&self, token: usize) -> Option<usize> {
        self.streams.iter().position(|s| s.has_handle(token))
    }

    fn stream(&mut self, control: &SessionControl, output: &str) -> &mut PlaybackStream {
        let token = control.identity_token();
        let exact = self
            .at_token(self.next_observation, token)
            .or_else(|| self.find_token(token));
        let instance = exact.is_none().then(|| control.instance_id()).flatten();
        if let Some(i) = exact.or_else(|| self.find_instance(instance.as_deref()?)) {
            self.next_observation = i + 1;
            let stream = &mut self.streams[i];
            if exact.is_some() && control.alternate.is_none() {
                let current = stream.control.as_mut().unwrap();
                current.output_generation = control.output_generation;
                current.alternate = None;
            } else {
                stream.control = Some(control.clone());
                stream.checks = Default::default();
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
            kind: Candidate,
            source: StreamSource::Other,
            observed: Observation::Missing,
            checks: Default::default(),
            links: None,
        })
    }

    pub(in crate::windows_app::audio) fn remember_independent(
        &mut self,
        control: &SessionControl,
        output: &str,
    ) -> Option<&Rc<str>> {
        let stream = self.stream(control, output);
        if stream.kind != PreservedMute {
            stream.kind = Independent;
        }
        stream.observed = Observation::Idle;
        stream.instance.as_ref()
    }

    pub(super) fn keep_independent_streams(&mut self) -> bool {
        self.reset_tracking(false)
    }

    fn reset_tracking(&mut self, retry: bool) -> bool {
        self.phase = PlaybackPhase::Observing;
        self.replacements = Replacements::default();
        let pending = |s: &PlaybackStream| {
            s.kind == Owned || (self.restore_failed && s.kind == MissingOriginal)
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
            s.links = None;
            if retry && pending(s) {
                self.phase = PlaybackPhase::Background;
                return true;
            }
            if s.kind == Owned || s.kind.was_missing() {
                return false;
            }
            // 재생을 기다리던 후보를 수동 음소거로 보면 다음 복귀 때도 소리가 나지 않을 수 있음
            let waiting = s.kind == Candidate && self.sources != 0;
            if !waiting && s.kind != PreservedMute {
                s.kind = Independent;
            }
            s.source = StreamSource::Other;
            s.control.is_some()
                || (self.owner.lifetime.is_some()
                    && (s.kind == PreservedMute || s.observed == Observation::OutputRemoved))
        });
        self.restore_failed &= self.phase == PlaybackPhase::Background;
        !self.streams.is_empty()
    }

    pub(super) fn finish_scan(&mut self, restore: &mut Restore<'_>) -> Result<bool, RestoreBlock> {
        self.reconcile_instance_ids();
        let mut tally = ScanTally::default();
        let mut incomplete_ids = false;
        let mut expired_candidates = false;
        self.streams.retain_mut(|s| {
            let keep = s.finish_observation(self.phase, self.owner.lifetime.is_some(), &mut tally);
            incomplete_ids |= keep && s.instance.is_none();
            expired_candidates |= keep && s.is_expired_candidate();
            keep
        });
        if expired_candidates && !incomplete_ids {
            // ID 대조가 끝났으면 만료된 후보는 정리하고, 장치가 분리돼 잠시 안 보이는 세션은 남겨 둠
            self.streams.retain(|s| !s.is_expired_candidate());
        }
        if self.phase == PlaybackPhase::Observing {
            return Ok(!self.streams.is_empty());
        }
        self.sources = self.sources.max(tally.originals);
        let error = if self.phase == PlaybackPhase::Background {
            if self.sources == 0 {
                return Ok(self.keep_independent_streams());
            }
            self.finish_replacements(tally.originals);
            None
        } else {
            self.finish_return(tally, incomplete_ids, restore)
        };
        if incomplete_ids {
            self.remember_separate_outputs();
        }
        error.map_or(Ok(true), Err)
    }
}
