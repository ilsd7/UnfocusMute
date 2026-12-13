use super::session::{SessionControl, SessionRecord, session_muted};
use crate::config::{TargetId, TargetLookup, TargetProcess};
use crate::windows_app::error::windows_error;
use crate::windows_app::process::ProcessLifetime;
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;
use windows::Win32::Media::Audio::ISimpleAudioVolume;
use windows::core::Interface;

// 같은 프로세스의 세션끼리 이름과 종료 감시 핸들을 공유
// PID가 재사용돼도 이전 프로세스의 핸들은 공유하지 않음
#[derive(Default)]
pub(super) struct SessionOwner {
    pub(super) name: Rc<str>,
    pub(super) pid: u32,
    pub(super) lifetime: Option<ProcessLifetime>,
}

impl SessionOwner {
    pub(super) fn open(name: &str, pid: u32) -> Rc<Self> {
        Rc::new(Self {
            name: name.into(),
            pid,
            lifetime: ProcessLifetime::open(pid).ok(),
        })
    }

    pub(super) fn share(self: &Rc<Self>) -> Rc<Self> {
        if self
            .lifetime
            .as_ref()
            .is_some_and(ProcessLifetime::is_running)
        {
            self.clone()
        } else {
            Self::open(&self.name, self.pid)
        }
    }

    pub(super) fn exited(&self) -> bool {
        self.lifetime
            .as_ref()
            .is_some_and(ProcessLifetime::has_exited)
    }
}

pub(super) struct OwnedSession {
    pub(super) record: SessionRecord,
    pub(super) owner: Rc<SessionOwner>,
    pub(super) output: Rc<str>,
    // 재시작 때 찾은 세션은 음소거 상태를 확인한 뒤에 볼륨 인터페이스를 보관
    volume: OnceCell<ISimpleAudioVolume>,
    // 행이 바뀔 수 있어 일치 여부는 재생 목록에서 다시 확인
    pub(super) stream_index: Cell<u32>,
    mute_in_flight: Cell<bool>,
    unmute_failed: Cell<bool>,
}

impl OwnedSession {
    pub(super) fn process_name_for(&self, pid: u32) -> Option<&str> {
        (self.record.control.pid == pid
            && self
                .owner
                .lifetime
                .as_ref()
                .is_some_and(|p| !p.has_exited()))
        .then_some(&self.owner.name)
    }

    pub(super) fn has_confirmed_mute(&self) -> bool {
        self.volume.get().is_some()
    }

    pub(super) fn awaiting_release(&self) -> bool {
        !self.has_confirmed_mute() || self.unmute_failed.get()
    }

    pub(super) fn read_volume(
        &self,
        control: &SessionControl,
    ) -> Result<(ISimpleAudioVolume, Option<bool>), String> {
        control.read_volume(|reading| match reading {
            // 이미 관리 중인 세션은 새 핸들에서 상태를 읽지 못해도 해제 가능
            Err(_) if self.has_confirmed_mute() => Ok(None),
            reading => reading.map(Some),
        })
    }

    pub(super) fn disconnected_after_error(&self) -> bool {
        self.owner.exited() && self.record.control.live_for_recovery().is_none()
    }

    // 공유 세션은 생성 프로세스가 종료된 뒤에도 같은 인스턴스 ID로 소리를 복구할 수 있음
    pub(super) fn accepts_control(&self, pid: u32, name: Option<&str>) -> bool {
        self.record.control.pid == pid
            && (name.is_none_or(|n| n == &*self.owner.name) || self.owner.exited())
            && (self.has_confirmed_mute() || !self.record.control.expired().unwrap_or(false))
    }

    pub(super) fn ended(&self) -> bool {
        self.owner.exited() || self.record.control.expired().unwrap_or(false)
    }
}

type SessionSnapshot = Rc<Vec<Rc<OwnedSession>>>;

pub(super) fn sessions_for_pid(
    sessions: &[Rc<OwnedSession>],
    pid: u32,
) -> impl Iterator<Item = &Rc<OwnedSession>> {
    let first = sessions.partition_point(|s| s.record.control.pid < pid);
    sessions[first..]
        .iter()
        .take_while(move |s| s.record.control.pid == pid)
}

#[derive(Default)]
pub(crate) struct LiveMutes {
    controls: RefCell<SessionSnapshot>,
    ending: Cell<bool>,
}

impl LiveMutes {
    pub(crate) fn is_empty(&self) -> bool {
        self.controls.borrow().is_empty()
    }

    pub(crate) fn ending(&self) -> bool {
        self.ending.get()
    }

    // COM 호출 중 종료 메시지가 와도 순회 중인 세션을 계속 쓸 수 있도록 참조를 따로 보관
    pub(super) fn snapshot(&self) -> SessionSnapshot {
        self.controls.borrow().clone()
    }

    // 스냅샷이 살아 있는 동안 수정하면 Rc::make_mut이 복사하므로 같은 버퍼면 재탐색 생략
    pub(super) fn unchanged(&self, previous: &[Rc<OwnedSession>]) -> bool {
        std::ptr::eq(self.controls.borrow().as_slice(), previous)
    }

    pub(super) fn get(&self, token: usize) -> Option<Rc<OwnedSession>> {
        self.controls
            .borrow()
            .iter()
            .find(|s| s.record.token == token)
            .cloned()
    }

    pub(super) fn contains(&self, session: &OwnedSession) -> bool {
        sessions_for_pid(&self.controls.borrow(), session.record.control.pid)
            .any(|s| s.record.token == session.record.token)
    }

    pub(super) fn known_control(&self, control: &SessionControl) -> Option<Rc<OwnedSession>> {
        if self.is_empty() {
            return None;
        }
        let token = control.identity_token();
        self.get(token).or_else(|| {
            let matches = SessionRecord::matching(control);
            sessions_for_pid(&self.snapshot(), control.pid)
                .find(|s| matches(&s.record) && s.accepts_control(control.pid, None))
                .cloned()
        })
    }

    pub(crate) fn process_name(&self, pid: u32) -> Option<String> {
        sessions_for_pid(&self.controls.borrow(), pid)
            .find_map(|s| s.process_name_for(pid).map(str::to_owned))
    }

    pub(super) fn remember(
        &self,
        owner: Rc<SessionOwner>,
        output: Rc<str>,
        record: SessionRecord,
        volume: Option<ISimpleAudioVolume>,
        previous: Option<&OwnedSession>,
    ) -> Rc<OwnedSession> {
        let session = Rc::new(OwnedSession {
            record,
            owner,
            output,
            volume: volume.map_or_else(OnceCell::new, OnceCell::from),
            stream_index: Cell::new(0),
            mute_in_flight: Cell::new(false),
            unmute_failed: Cell::new(previous.is_some_and(|old| old.unmute_failed.get())),
        });
        self.track(&session, previous);
        session
    }

    pub(super) fn track(&self, session: &Rc<OwnedSession>, previous: Option<&OwnedSession>) {
        // PID와 인스턴스 ID로 정렬한 목록 하나를 조회와 종료 처리에서 공유
        let mut current = self.controls.borrow_mut();
        let rows = Rc::make_mut(&mut current);
        let replaced = rows
            .iter()
            .position(|s| s.record.token == session.record.token)
            .map(|i| rows.remove(i));
        let at = rows.partition_point(|s| s.record.instance_key() < session.record.instance_key());
        rows.insert(at, session.clone());
        // COM 해제 중 재진입에 대비해 가변 대여부터 끝냄
        drop(current);
        drop(replaced);
        if let Some(old) = previous
            && old.record.token != session.record.token
        {
            self.forget(old);
        }
    }

    pub(super) fn set(
        &self,
        session: &OwnedSession,
        mute: bool,
        observed: Option<bool>,
    ) -> Result<bool, String> {
        let control = &session.record.control;
        let (volume, current) = match session.volume.get() {
            Some(volume) => (
                volume,
                observed.or_else(|| control.with_volume(volume, session_muted).ok()),
            ),
            None => {
                let (volume, observed) = session.read_volume(control)?;
                (session.volume.get_or_init(|| volume), observed)
            }
        };
        let set_mute = |muted| {
            let op = if muted {
                "SetMute(true)"
            } else {
                "SetMute(false)"
            };
            control
                .with_volume(volume, |v| {
                    // 첫 시도가 실패한 사이 이미 음소거됐다면 UnfocusMute가 끈 소리로 기록하지 않음
                    if muted
                        && v.as_raw() != volume.as_raw()
                        && session_muted(v).map_err(|e| ("GetMute", e))?
                    {
                        return Ok(false);
                    }
                    unsafe { v.SetMute(muted, std::ptr::null()) }
                        .map(|()| true)
                        .map_err(|e| (op, e))
                })
                .map_err(|(op, error)| {
                    windows_error(format_args!("ISimpleAudioVolume::{op}"), error)
                })
        };
        let mut restore = current != Some(false);
        if mute && !self.ending() {
            if current == Some(true) {
                // 재시작 때 인계받은 세션도 UnfocusMute가 음소거한 세션과 같은 복구 대상
                return Ok(true);
            }
            session.mute_in_flight.set(true);
            let result = set_mute(true);
            session.mute_in_flight.set(false);
            if !matches!(result, Ok(true)) && current == Some(false) {
                self.forget(session);
                return result;
            }
            result?;
            if !self.ending() {
                return Ok(true);
            }
            // 종료 처리에서 풀어 둔 세션이 뒤늦게 끝난 SetMute로 다시 음소거됐을 수 있음
            restore = true;
        }
        if restore {
            set_mute(false).inspect_err(|_| session.unmute_failed.set(true))?;
        }
        session.unmute_failed.set(false);
        if !session.mute_in_flight.get() {
            self.forget(session);
        }
        Ok(false)
    }

    pub(super) fn forget(&self, session: &OwnedSession) -> Option<Rc<OwnedSession>> {
        let mut rows = self.controls.borrow_mut();
        let i = rows
            .iter()
            .position(|s| s.record.token == session.record.token)?;
        Some(Rc::make_mut(&mut rows).remove(i))
    }

    pub(crate) fn release_all(&self) -> Option<String> {
        self.release_sessions(|_| true, |_| {}).1
    }

    pub(super) fn release_sessions(
        &self,
        include: impl Fn(&OwnedSession) -> bool,
        mut restored: impl FnMut(&OwnedSession),
    ) -> (Vec<Rc<OwnedSession>>, Option<String>) {
        let mut remaining = Vec::new();
        let mut error = None;
        for session in self.snapshot().iter().filter(|s| include(s)) {
            if let Err(detail) = self.set(session, false, None) {
                error.get_or_insert(detail);
            } else if !session.mute_in_flight.get() {
                restored(session);
                continue;
            }
            remaining.push(Rc::clone(session));
        }
        (remaining, error)
    }

    pub(crate) fn end_session(&self) -> bool {
        // SetMute 도중 종료 알림이 다시 와도 음소거 해제는 한 번만 시작
        if self.ending.replace(true) {
            return false;
        }
        self.release_all();
        true
    }

    pub(crate) fn any(&self, matches: impl Fn(&str, u32) -> bool) -> bool {
        self.controls
            .borrow()
            .iter()
            .any(|s| matches(&s.owner.name, s.record.control.pid))
    }

    pub(super) fn awaiting_release(&self, target: &TargetId) -> bool {
        self.controls.borrow().iter().any(|s| {
            target.name == s.owner.name
                && target.matches_pid(s.record.control.pid)
                && s.awaiting_release()
        })
    }

    pub(super) fn visit_registered_targets(
        &self,
        targets: &[TargetProcess],
        mut visit: impl FnMut(usize, bool),
    ) {
        for session in self.controls.borrow().iter() {
            let matches = targets.session_targets(&session.owner.name, session.record.control.pid);
            let has_enabled = matches.iter().flatten().any(|&i| targets[i].enabled);
            let mut assigned = matches.map(|rule| {
                rule.filter(|&i| targets[i].enabled || (!has_enabled && targets[i].managed_muted))
            });
            // 모두 일시 중지 상태이고 음소거 기록도 없으면 범위가 좁은 PID 등록을 우선
            if assigned == [None; 2] {
                let [by_name, by_pid] = matches;
                assigned[0] = by_pid.or(by_name);
            }
            for i in assigned.into_iter().flatten() {
                visit(i, session.has_confirmed_mute());
            }
        }
    }
}
