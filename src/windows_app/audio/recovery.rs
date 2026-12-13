mod session;
mod target;

use super::playback::{BackgroundMutes, RestoreBlock};
use super::session::SessionControl;
use super::{endpoints::endpoint_index, live::LiveMutes};
use crate::config::{AppConfig, TargetId, TargetLookup, TargetProcess};
use std::rc::{Rc, Weak};
use target::RecoveryTarget;

// 재시작 전후의 세션을 인스턴스 ID로 짝짓기 어려워 설정에는 등록별 복구 여부만 남김
// 비정상 종료나 해제 실패로 기록이 남으면 해당 등록에서 처음 찾은 음소거 세션을 함께 복구. 이때는 누가 껐는지 구분할 수 없음
#[derive(Default)]
pub(crate) struct MuteRecovery {
    pub(super) queue: RecoveryQueue,
    pub(super) observations: super::observations::Observations,
    // 같은 이름의 다른 PID까지 복구하지 않도록 함께 일시 중지한 등록 쌍은 메모리에만 보관
    pub(super) joint_pauses: Vec<TargetId>,
    pub(super) background: BackgroundMutes,
    // 화면에는 확인한 세션만 표시하고 파일에는 해제 대기 중인 등록도 기록
    confirmed: Vec<usize>,
    marked: Vec<usize>,
    saved: Vec<usize>,
    source: Weak<Vec<TargetProcess>>,
}

#[derive(Default)]
pub(super) struct RecoveryQueue {
    pending: Vec<RecoveryTarget>,
    pub(super) retries: Vec<(Rc<str>, Option<u32>)>,
}

#[derive(Default)]
struct OutputCoverage {
    known: Vec<(Rc<str>, bool)>,
    // 목록에 없는 출력에서도 복구할 세션을 찾아야 하면 true
    search_new: bool,
}

impl OutputCoverage {
    // 인계할 때는 양쪽에 남은 출력을 합치고, 조회 뒤에는 여전히 확인하지 못한 출력만 남김
    fn combine(&mut self, other: &Self, combine: fn(bool, bool) -> bool) {
        let search_new = combine(self.search_new, other.search_new);
        for (id, pending) in &mut self.known {
            *pending = combine(*pending, other.pending(id));
        }
        for (id, pending) in &other.known {
            let pending = combine(self.search_new, *pending);
            if pending || search_new {
                self.entry(id, pending);
            }
        }
        self.search_new = search_new;
        if !search_new {
            self.known.retain(|(_, pending)| *pending);
        }
    }

    fn pending(&self, id: &str) -> bool {
        endpoint_index(&self.known, id).map_or(self.search_new, |i| self.known[i].1)
    }

    fn entry(&mut self, id: &str, pending: bool) -> &mut bool {
        let i = endpoint_index(&self.known, id).unwrap_or_else(|i| {
            self.known.insert(i, (id.into(), pending));
            i
        });
        &mut self.known[i].1
    }
}

#[derive(Default)]
pub(super) struct RecoveryInventory {
    coverage: OutputCoverage,
    pub(super) identified: Vec<usize>,
    pub(super) unidentified: Vec<(Rc<str>, SessionControl)>,
    pub(super) found: Vec<(Rc<str>, Rc<str>, SessionControl)>,
    pub(super) blocked: Vec<(Rc<str>, u32, RestoreBlock)>,
}

impl RecoveryInventory {
    pub(super) fn record_output(&mut self, output: &str, failed: bool) {
        *self.coverage.entry(output, false) |= failed;
    }

    pub(super) fn finish_enumeration(&mut self, enumerated: bool) -> bool {
        self.coverage.search_new = !enumerated;
        enumerated && !self.coverage.known.iter().any(|&(_, failed)| failed)
    }

    pub(super) fn unverified(&self, id: &str) -> bool {
        self.coverage.pending(id)
    }
}

impl MuteRecovery {
    pub(crate) fn new(config: &AppConfig) -> Self {
        let mut recovery = Self::default();
        for t in config.targets.iter().filter(|t| t.managed_muted) {
            let rule = RecoveryTarget::new(t.owned_identity(), t.pid, None);
            recovery.queue.pending.push_mut(rule).restart_search();
        }
        recovery
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.queue.is_empty() && !self.background.armed()
    }

    pub(crate) fn observe_intermediate_foregrounds(
        &mut self,
        pids: &[u32],
        names: &mut crate::windows_app::process::ProcessNameResolver,
    ) {
        self.background
            .observe_intermediate_foregrounds(pids, names);
    }

    pub(crate) fn finish_pause(&mut self, live: &LiveMutes) {
        for (name, pid) in self.background.pending() {
            if !live.any(|n, p| n == name && p == pid) {
                self.queue.retries.push((name.into(), Some(pid)));
            }
        }
        self.background.stop_waiting();
    }

    pub(super) fn keep_paused_recovery(&mut self, stopped: &mut Self, live: &LiveMutes) {
        stopped.finish_pause(live);
        self.queue.pending.append(&mut stopped.queue.pending);
        self.queue.retries.append(&mut stopped.queue.retries);
    }

    pub(crate) fn sync_registrations(&mut self, targets: &[TargetProcess]) {
        self.joint_pauses.retain(|id| {
            [id.key(), (&*id.name, None)]
                .into_iter()
                .all(|key| targets.find_target(key).is_some_and(|t| !t.enabled))
        });
        self.queue
            .pending
            .retain(|rule| targets.target_index(rule.owner()).is_some());
        self.background.retain_registrations(targets);
    }

    pub(super) fn take_targets(
        &mut self,
        targets: &[TargetProcess],
        release: impl Fn(&str, u32) -> bool,
    ) -> Self {
        let mut stopped = Self::default();
        stopped.queue.pending = self
            .queue
            .pending
            .extract_if(.., |rule| targets.target_index(rule.owner()).is_some())
            .collect();
        stopped.background = self.background.take_where(release);
        stopped
    }

    pub(crate) fn pending_detail(&self) -> Option<String> {
        self.queue
            .pending
            .iter()
            .find_map(RecoveryTarget::pending_detail)
    }

    pub(crate) fn reload(&mut self, config: &mut AppConfig, live: &LiveMutes) -> bool {
        self.sync_registrations(&config.targets);
        self.update_markers(live, config)
    }

    pub(crate) fn update_markers(&mut self, live: &LiveMutes, config: &mut AppConfig) -> bool {
        let targets = &config.targets;
        self.measure(live, targets);
        self.queue.arm_retries(targets);
        self.queue
            .pending
            .retain(|r| r.active() || live.awaiting_release(&r.scope));
        for rule in self.queue.pending.iter().filter(|r| r.active()) {
            if let Some(i) = targets.target_index(rule.owner()) {
                self.marked.push(i);
            }
        }
        for (name, pid) in self.background.pending() {
            for i in targets.session_targets(name, pid).into_iter().flatten() {
                if targets[i].enabled {
                    self.marked.push(i);
                }
            }
        }
        self.marked.sort_unstable();
        self.marked.dedup();
        // Weak로 직전 목록을 식별하면 편집 시 Rc::make_mut이 목록을 복사하지 않고 Weak만 무효화할 수 있음
        let changed = if self.source.as_ptr() == Rc::as_ptr(targets) {
            if self.saved == self.marked {
                return false;
            }
            // 등록 목록이 그대로면 행 번호도 같으므로 전체 목록을 다시 훑을 필요가 없음
            let rows = config.targets_mut();
            for &i in &self.saved {
                rows[i].managed_muted = false;
            }
            for &i in &self.marked {
                rows[i].managed_muted = true;
            }
            true
        } else {
            let mut indices = self.marked.iter().copied().peekable();
            config.set_mute_markers(|i| indices.next_if_eq(&i).is_some())
        };
        self.source = Rc::downgrade(&config.targets);
        std::mem::swap(&mut self.saved, &mut self.marked);
        changed
    }

    pub(crate) fn measure(&mut self, live: &LiveMutes, targets: &[TargetProcess]) {
        self.confirmed.clear();
        self.marked.clear();
        live.visit_registered_targets(targets, |i, confirmed| {
            self.marked.push(i);
            if confirmed {
                self.confirmed.push(i);
            }
        });
        self.confirmed.sort_unstable();
        self.confirmed.dedup();
    }

    pub(crate) fn is_confirmed(&self, index: usize) -> bool {
        self.confirmed.binary_search(&index).is_ok()
    }

    pub(crate) fn confirmed(&self) -> &[usize] {
        &self.confirmed
    }
}

impl RecoveryQueue {
    pub(super) fn is_empty(&self) -> bool {
        self.retries.is_empty() && !self.pending.iter().any(RecoveryTarget::active)
    }

    pub(super) fn may_match_pid(&self, pid: u32) -> bool {
        self.pending.iter().any(|r| r.may_match_pid(pid))
    }

    pub(super) fn searches_output(&self, output: &str) -> bool {
        self.pending.iter().any(|r| r.searches_output(output))
    }

    pub(super) fn finish_inventory(
        &mut self,
        mut inventory: RecoveryInventory,
        live: &LiveMutes,
        final_complete: bool,
        mut matches_name: impl FnMut(u32, &str) -> Option<bool>,
    ) -> Option<RestoreBlock> {
        for (output, control) in inventory.unidentified.drain(..) {
            self.hold_unidentified(&output, &control);
        }
        self.pending
            .retain_mut(|rule| rule.finish(&inventory, live, final_complete, &mut matches_name));

        // 다른 출력에서 이미 복구한 앱은 별도의 등록이 대기 중이어도 경고하지 않음
        inventory
            .blocked
            .into_iter()
            .find_map(|(name, pid, reason)| {
                self.pending
                    .iter()
                    .any(|r| r.scope.name == name && r.may_match_pid(pid))
                    .then_some(reason)
            })
    }

    pub(super) fn arm_retries(&mut self, targets: &[TargetProcess]) {
        self.pending.retain_mut(|rule| {
            if rule.refresh_retry_scope(targets) {
                return true;
            }
            if rule.active() {
                self.retries.push((rule.scope.name.clone(), None));
            }
            false
        });
        for (name, pid) in std::mem::take(&mut self.retries) {
            let [file, exact] = targets.recovery_targets(&name, pid, false);
            for owner in [file, exact].into_iter().flatten() {
                self.rule_for(exact.unwrap_or(owner).owned_identity(), owner.pid, pid)
                    .restart_search();
            }
        }
    }
}

#[cfg(test)]
#[test]
fn idle_checks_clear_markers_from_local_edits_and_replaced_settings() {
    let mut recovery = MuteRecovery::default();
    let live = LiveMutes::default();
    let mut config = crate::fixtures::config(&["a.exe", "b.exe"]);
    assert!(!recovery.update_markers(&live, &mut config));
    for replace_list in [false, true] {
        if replace_list {
            config = crate::fixtures::config(&["other.exe"]);
        }
        config.targets_mut()[0].managed_muted = true;
        assert!(recovery.update_markers(&live, &mut config));
        assert!(!config.has_mute_recovery() && !recovery.is_confirmed(0));
        assert!(!recovery.update_markers(&live, &mut config));
    }
}
