mod session;
mod target;

use super::playback::{BackgroundMutes, RestoreBlock};
use super::session::SessionControl;
use super::{endpoints::endpoint_index, live::LiveMutes};
use crate::config::{AppConfig, TargetId, TargetLookup, TargetProcess};
use std::collections::HashSet;
use std::rc::Rc;
use target::RecoveryTarget;

// 재시작 전후의 세션을 인스턴스 ID로 짝짓기 어려워 설정에는 등록별 복구 여부만 남김
// 비정상 종료나 해제 실패로 기록이 남으면 해당 등록에서 처음 찾은 음소거 세션을 함께 복구. 이때는 누가 껐는지 구분할 수 없음
#[derive(Default)]
pub(crate) struct MuteRecovery {
    pending: Vec<RecoveryTarget>,
    // 같은 이름의 다른 PID까지 복구하지 않도록 함께 일시 중지한 등록 쌍은 메모리에만 보관
    pub(super) joint_pauses: Vec<TargetId>,
    pub(super) retry_registrations: Vec<(String, Option<u32>)>,
    pub(super) background: BackgroundMutes,
    // Some(false)도 복구 대상으로 저장. 목록과 트레이에는 Some(true)만 음소거로 표시
    markers: Vec<Option<bool>>,
    confirmed: usize,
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
    pub(super) identified: HashSet<usize>,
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
        Self {
            pending: config
                .targets
                .iter()
                .filter(|t| t.managed_muted)
                .map(|target| {
                    let mut rule = RecoveryTarget::new(target.owned_identity(), target.pid, None);
                    rule.restart_search();
                    rule
                })
                .collect(),
            ..Self::default()
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        !self.pending.iter().any(RecoveryTarget::active)
            && self.retry_registrations.is_empty()
            && !self.background.armed()
    }

    pub(crate) fn finish_pause(&mut self, live: &LiveMutes) {
        for (name, pid) in self.background.pending() {
            if !live.any(|n, p| n == name && p == pid) {
                self.retry_registrations.push((name.to_owned(), Some(pid)));
            }
        }
        self.background.stop_waiting();
    }

    pub(super) fn keep_paused_recovery(&mut self, stopped: &mut Self, live: &LiveMutes) {
        stopped.finish_pause(live);
        self.pending.append(&mut stopped.pending);
        self.retry_registrations
            .append(&mut stopped.retry_registrations);
    }

    pub(crate) fn sync_registrations(&mut self, targets: &[TargetProcess]) {
        self.joint_pauses.retain(|id| {
            [id.key(), (&*id.name, None)]
                .into_iter()
                .all(|key| targets.find_target(key).is_some_and(|t| !t.enabled))
        });
        self.pending
            .retain(|rule| targets.target_index(rule.owner()).is_some());
        self.background.retain_registrations(targets);
    }

    pub(super) fn take_targets(
        &mut self,
        targets: &[TargetProcess],
        release: impl Fn(&str, u32) -> bool,
    ) -> Self {
        Self {
            pending: self
                .pending
                .extract_if(.., |rule| targets.target_index(rule.owner()).is_some())
                .collect(),
            background: self.background.take_where(release),
            ..Self::default()
        }
    }

    pub(crate) fn pending_detail(&self) -> Option<String> {
        self.pending.iter().find_map(RecoveryTarget::pending_detail)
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

    pub(crate) fn reload(&mut self, config: &mut AppConfig, live: &LiveMutes) -> bool {
        self.sync_registrations(&config.targets);
        self.update_markers(live, config)
    }

    pub(super) fn arm_retries(&mut self, targets: &[TargetProcess]) {
        self.pending.retain_mut(|rule| {
            if rule.refresh_retry_scope(targets) {
                return true;
            }
            if rule.active() {
                self.retry_registrations
                    .push((rule.scope.name.to_string(), None));
            }
            false
        });
        for (name, pid) in std::mem::take(&mut self.retry_registrations) {
            let [file, exact] = targets.recovery_targets(&name, pid, false);
            for owner in [file, exact].into_iter().flatten() {
                self.rule_for(exact.unwrap_or(owner).owned_identity(), owner.pid, pid)
                    .restart_search();
            }
        }
    }

    pub(crate) fn update_markers(&mut self, live: &LiveMutes, config: &mut AppConfig) -> bool {
        let targets = &config.targets;
        self.measure(live, targets);
        self.arm_retries(targets);
        self.pending
            .retain(|r| r.active() || live.awaiting_release(&r.scope));
        for rule in self.pending.iter().filter(|r| r.active()) {
            if let Some(i) = targets.target_index(rule.owner()) {
                self.markers[i].get_or_insert(false);
            }
        }
        for (name, pid) in self.background.pending() {
            for i in targets.session_targets(name, pid).into_iter().flatten() {
                if targets[i].enabled {
                    self.markers[i].get_or_insert(false);
                }
            }
        }
        config.set_mute_markers(|i| self.markers[i].is_some())
    }

    pub(crate) fn measure(&mut self, live: &LiveMutes, targets: &[TargetProcess]) {
        self.confirmed = 0;
        self.markers.clear();
        self.markers.resize(targets.len(), None);
        live.visit_registered_targets(targets, |i, confirmed| {
            let previous = self.markers[i].get_or_insert(false);
            self.confirmed += usize::from(confirmed && !*previous);
            *previous |= confirmed;
        });
    }

    pub(crate) fn is_confirmed(&self, index: usize) -> bool {
        matches!(self.markers.get(index), Some(Some(true)))
    }

    pub(crate) fn confirmed_count(&self) -> usize {
        self.confirmed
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
