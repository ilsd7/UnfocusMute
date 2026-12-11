use super::{LiveMutes, MuteRecovery, OutputCoverage, RecoveryInventory, session::RecoverySession};
use crate::config::{TargetId, TargetLookup, TargetProcess};
use crate::windows_app::{
    audio::session::{SessionControl, SessionRecord},
    process::ProcessLifetime,
};
use std::rc::Rc;

pub(super) struct RecoveryTarget {
    pub(super) scope: TargetId,
    owner_pid: Option<u32>,
    coverage: OutputCoverage,
    // 같은 등록의 재시도가 모두 끝날 때까지 이미 확인한 세션을 다시 복구하지 않도록 기억
    seen: Vec<SessionRecord>,
    held: Vec<Rc<RecoverySession>>,
    // 재시도는 실패한 PID별로 구분하고, 프로세스가 끝나면 파일명 등록만 다음 실행을 기다림
    retry_pid: Option<u32>,
    retry_process: Option<ProcessLifetime>,
}

impl RecoveryTarget {
    // 파일명 등록에 복구 기록을 남겨도 실제 재시도는 실패한 PID 하나에만 해당할 수 있음
    pub(super) fn owner(&self) -> (&str, Option<u32>) {
        (&self.scope.name, self.owner_pid)
    }

    pub(super) fn new(scope: TargetId, owner_pid: Option<u32>, retry_pid: Option<u32>) -> Self {
        Self {
            retry_process: retry_pid.and_then(|pid| ProcessLifetime::open(pid).ok()),
            scope,
            owner_pid,
            coverage: OutputCoverage::default(),
            seen: Vec::new(),
            held: Vec::new(),
            retry_pid,
        }
    }

    fn held_for<'a>(
        &'a self,
        control: &'a SessionControl,
    ) -> impl Iterator<Item = &'a Rc<RecoverySession>> {
        let same = SessionRecord::matching(control);
        self.held.iter().filter(move |s| s.matches(&same))
    }

    pub(super) fn may_match_pid(&self, pid: u32) -> bool {
        self.scope.matches_pid(pid)
            && (!self.held_only() || self.held.iter().any(|s| s.session.control.pid == pid))
    }

    fn held_only(&self) -> bool {
        !self.coverage.search_new && self.coverage.known.is_empty()
    }

    pub(super) fn active(&self) -> bool {
        !self.held_only() || !self.held.is_empty()
    }

    pub(super) fn restart_search(&mut self) {
        self.coverage.search_new = true;
        self.coverage.known.clear();
    }

    pub(super) fn refresh_retry_scope(&mut self, targets: &[TargetProcess]) -> bool {
        let Some(pid) = self.retry_pid else {
            return true;
        };
        if self.scope.pid.is_none()
            && targets.recovery_targets(&self.scope.name, Some(pid), false)[1].is_some()
        {
            self.scope.pid = Some(pid);
        }
        !self
            .retry_process
            .as_ref()
            .is_some_and(ProcessLifetime::has_exited)
    }

    pub(super) fn searches_output(&self, output: &str) -> bool {
        self.coverage.pending(output)
    }

    fn has_seen(&self, control: &SessionControl) -> bool {
        self.seen.iter().any(SessionRecord::matching(control))
    }

    fn is_new_on_output(&self, output: &str, control: &SessionControl) -> bool {
        self.searches_output(output) && !self.has_seen(control)
    }

    pub(super) fn finish(
        &mut self,
        inventory: &RecoveryInventory,
        live: &LiveMutes,
        final_complete: bool,
        matches_name: &mut impl FnMut(u32, &str) -> Option<bool>,
    ) -> bool {
        self.held.retain(|s| {
            !inventory.identified.contains(&s.session.token)
                && !s.process.as_ref().is_some_and(ProcessLifetime::has_exited)
                && s.session.control.may_need_restore()
        });
        let found = inventory.found.iter().filter(|(_, name, control)| {
            name == &self.scope.name && self.scope.matches_pid(control.pid)
        });
        let exit_pid = if self.retry_pid.is_some() {
            self.owner_pid
        } else {
            self.scope.pid
        };
        if self.coverage.search_new
            && self.coverage.known.is_empty()
            && found.clone().all(|(_, _, control)| self.has_seen(control))
            && (!final_complete
                || exit_pid.is_none_or(|pid| matches_name(pid, &self.scope.name) == Some(true)))
        {
            return true;
        }
        self.coverage.combine(&inventory.coverage, |a, b| a && b);
        if !self.active() && !live.awaiting_release(&self.scope) {
            return false;
        }
        for (output, _, control) in found {
            // 목록 밖에서 이름을 확인한 핸들은 같은 출력의 다른 세션까지 확인한 것으로 보지 않음
            if self.coverage.search_new {
                self.coverage.entry(output, true);
            }
            if !self.has_seen(control) {
                self.seen.push(SessionRecord::new(control.clone()));
            }
        }
        true
    }

    pub(super) fn pending_detail(&self) -> Option<String> {
        let pid = self.held.first()?.session.control.pid;
        Some(format!(
            "could not verify pending muted session for {} (PID {pid})",
            self.scope.name
        ))
    }

    fn transfer_pid(&mut self, pid: u32, next: &mut Self) {
        let seen = self.seen.extract_if(.., |s| s.control.pid == pid);
        let previous = next.seen.len();
        next.seen.extend(seen);
        // 파일명 등록에서 이 PID의 이름을 아직 확인하지 못했으면 대기 중인 핸들만 인계
        if self.scope.pid.is_some() || self.retry_pid == Some(pid) || next.seen.len() != previous {
            next.coverage.combine(&self.coverage, |a, b| a || b);
        }
        next.held
            .extend(self.held.extract_if(.., |s| s.session.control.pid == pid));
    }
}

impl MuteRecovery {
    pub(in crate::windows_app::audio) fn held_sessions(
        &self,
    ) -> impl Iterator<Item = &RecoverySession> {
        self.pending
            .iter()
            .flat_map(|r| r.held.iter().map(Rc::as_ref))
    }

    pub(super) fn rule_for(
        &mut self,
        scope: TargetId,
        owner: Option<u32>,
        retry_pid: Option<u32>,
    ) -> &mut RecoveryTarget {
        let key = (&*scope.name, owner);
        if let Some(i) = self.pending.iter().position(|r| {
            r.owner() == key
                && r.retry_pid == retry_pid
                && (retry_pid.is_some() || r.scope.key() == scope.key())
        }) {
            let rule = &mut self.pending[i];
            rule.scope.pid = rule.scope.pid.or(scope.pid);
            return rule;
        }
        let mut next = RecoveryTarget::new(scope, owner, retry_pid);
        if retry_pid.is_some() {
            let key = (next.scope.name.as_ref(), owner);
            for row in self
                .pending
                .iter()
                .filter(|r| r.owner() == key)
                .flat_map(|r| &r.seen)
            {
                if next.scope.matches_pid(row.control.pid) && !next.has_seen(&row.control) {
                    next.seen.push(row.clone());
                }
            }
        }
        self.pending.push_mut(next)
    }

    pub(super) fn hold_unidentified(&mut self, output: &str, control: &SessionControl) {
        let mut held = None;
        for rule in &mut self.pending {
            if rule.scope.matches_pid(control.pid)
                && rule.is_new_on_output(output, control)
                && rule.held_for(control).next().is_none()
            {
                rule.held.push(Rc::clone(
                    held.get_or_insert_with(|| RecoverySession::capture(output, control)),
                ));
            }
        }
    }

    pub(in crate::windows_app::audio) fn hand_off<'a>(
        &mut self,
        stopped: &mut Self,
        registrations: &[TargetProcess],
        owners: impl Fn(&str, u32) -> [Option<&'a TargetProcess>; 2],
    ) {
        stopped.pending.retain_mut(|rule| {
            if let Some(pid) = rule.retry_pid.or(rule.scope.pid) {
                let [file, exact] = owners(&rule.scope.name, pid);
                let Some(owner) = exact.or(file) else {
                    return true;
                };
                let scope = TargetId {
                    pid: Some(pid),
                    ..rule.scope.clone()
                };
                let next = self.rule_for(scope, owner.pid, rule.retry_pid);
                rule.transfer_pid(pid, next);
                if let Some(process) = rule.retry_process.take() {
                    next.retry_process = Some(process);
                }
                return false;
            }
            let name = rule.scope.name.clone();
            let first = registrations.partition_point(|t| t.name < name);
            for t in registrations[first..].iter().take_while(|t| t.name == name) {
                let Some(pid) = t.pid else { continue };
                let known = rule.seen.iter().any(|s| s.control.pid == pid)
                    || rule.held.iter().any(|s| s.session.control.pid == pid);
                if known && owners(&name, pid)[1].is_some() {
                    rule.transfer_pid(pid, self.rule_for(t.owned_identity(), t.pid, None));
                }
            }
            true
        });
    }

    pub(in crate::windows_app::audio) fn retire_control(
        &mut self,
        name: &str,
        control: &SessionControl,
        resume: bool,
    ) -> bool {
        let matches = SessionRecord::matching(control);
        let mut owners = Vec::new();
        for rule in &mut self.pending {
            if rule.scope.name.as_ref() == name && rule.scope.matches_pid(control.pid) {
                let before = rule.seen.len();
                rule.seen.retain(|s| !matches(s));
                if resume && before != rule.seen.len() {
                    owners.push((rule.scope.clone(), rule.owner_pid));
                }
            }
        }
        let resumed = !owners.is_empty();
        for (scope, owner) in owners {
            self.rule_for(scope, owner, Some(control.pid))
                .restart_search();
        }
        resumed
    }

    pub(in crate::windows_app::audio) fn identify(
        &self,
        output: &str,
        name: Option<&str>,
        control: &SessionControl,
        inventory: &mut RecoveryInventory,
    ) -> Option<&Rc<str>> {
        let mut matched = None;
        for rule in self
            .pending
            .iter()
            .filter(|r| r.scope.matches_pid(control.pid))
        {
            let same_name = Some(rule.scope.name.as_ref()) == name;
            let mut found = same_name && rule.is_new_on_output(output, control);
            for held in rule.held_for(control) {
                inventory.identified.insert(held.session.token);
                found = true;
            }
            if same_name && found {
                matched = Some(&rule.scope.name);
            }
        }
        matched
    }

    pub(in crate::windows_app::audio) fn needs_name(
        &self,
        output: &str,
        control: &SessionControl,
    ) -> bool {
        self.pending.iter().any(|rule| {
            rule.scope.matches_pid(control.pid)
                && (rule.is_new_on_output(output, control)
                    || rule.held_for(control).next().is_some())
        })
    }
}
