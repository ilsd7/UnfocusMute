use crate::windows_app::{
    audio::session::{SessionControl, SessionRecord, SessionSource},
    process::{ProcessLifetime, ProcessNameResolver},
};
use std::rc::Rc;

pub(in crate::windows_app::audio) struct RecoverySession {
    pub(in crate::windows_app::audio) session: SessionRecord,
    pub(in crate::windows_app::audio) output: Rc<str>,
    pub(super) process: Option<ProcessLifetime>,
}

impl RecoverySession {
    pub(super) fn capture(output: &str, control: &SessionControl) -> Rc<Self> {
        Rc::new(Self {
            session: SessionRecord::new(control.clone()),
            output: output.into(),
            process: ProcessLifetime::open(control.pid).ok(),
        })
    }

    pub(in crate::windows_app::audio) fn process_name<'a, S: SessionSource>(
        &self,
        names: &'a mut ProcessNameResolver,
    ) -> Option<&'a str> {
        // 이름을 읽는 사이에도 PID가 재사용될 수 있어 조회 전후에 원래 프로세스의 종료 여부를 확인
        let process = self.process.as_ref()?;
        if process.has_exited() || !self.session.control.may_need_restore() {
            return None;
        }
        let name = S::process_name(names, self.session.control.pid)?;
        (!process.has_exited()).then_some(name)
    }

    pub(super) fn matches(&self, same_session: &impl Fn(&SessionRecord) -> bool) -> bool {
        let process = self.process.as_ref();
        same_session(&self.session)
            && !process.is_some_and(ProcessLifetime::has_exited)
            && self.session.control.expired() != Ok(true)
    }
}
