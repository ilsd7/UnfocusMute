use super::super::session::SessionRecord;
use super::{LiveMutes, MutePass, Observation, OwnedSession, sessions_for_pid};
use std::rc::Rc;

// 같은 세션이어도 다시 가져온 COM 인터페이스 주소는 다를 수 있음
pub(super) fn previous_instance<'a>(
    previous: &'a [Rc<OwnedSession>],
    live: &LiveMutes,
    id: &str,
    pid: u32,
) -> Option<&'a OwnedSession> {
    match previous.binary_search_by(|s| s.record.instance_key().cmp(&(pid, Some(id)))) {
        Ok(index) => Some(&previous[index]),
        Err(_) => sessions_for_pid(previous, pid)
            .take_while(|s| s.record.instance.is_none())
            .find(|s| {
                live.contains(s.record.token)
                    && s.record.control.instance_id().as_deref() == Some(id)
            })
            .map(Rc::as_ref),
    }
}

impl MutePass<'_> {
    pub(super) fn apply_owned(
        &self,
        session: &mut Rc<OwnedSession>,
        observation: Observation,
        wanted: bool,
    ) -> Result<bool, String> {
        let apply = |s: &OwnedSession, observed, verified: bool| {
            let mute = if verified {
                wanted && !s.process_exited()
            } else {
                wanted && !s.ended()
            };
            self.live.set(s, mute, observed)
        };
        let Observation::Replacement(mut control, mut verified) = observation else {
            return apply(session, None, matches!(observation, Observation::Live));
        };
        let current_is_live = session.record.control.live_for_recovery() == Some(true);
        let remuting = wanted && !session.process_exited() && !self.live.ending();
        let first = current_is_live.then(|| self.live.set(session, remuting, None));
        let (volume, observed) = match first {
            Some(Ok(muted)) => return Ok(muted),
            Some(Err(error)) if remuting && !self.live.ending() => {
                // 앞서 확인한 상태가 다른 핸들의 것일 수 있음
                verified &= control.alternate.is_none();
                control = control
                    .untried_handle(&session.record.control)
                    .ok_or(error)?;
                let (volume, muted) = control.read_volume(&session.name, std::convert::identity)?;
                if muted {
                    return Ok(self.live.contains(session.record.token));
                }
                (volume, Some(false))
            }
            _ => session.read_volume(&control)?,
        };
        let record = SessionRecord::capture(control, None, session.record.instance.clone());
        let next = self.live.remember(
            &session.name,
            &session.output,
            record,
            Some(volume),
            Some(session),
        );
        let result = apply(&next, observed, verified);
        if result.is_err() && current_is_live && self.live.contains(next.record.token) {
            // 새 핸들로도 상태를 바꾸지 못하면 아직 살아 있는 기존 핸들로 다음에 재시도
            self.live.track(session, Some(&next));
        } else {
            *session = next;
        }
        result
    }
}
