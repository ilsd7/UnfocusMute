mod display_order;
pub(crate) use display_order::TargetMove;

use super::{AppConfig, names::*};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;
use std::rc::Rc;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct TargetProcess {
    // 메모리에서는 파일명과 PID로 정렬하므로 사용자가 정한 순서는 1부터 따로 기록
    #[serde(skip)]
    pub(crate) display_order: Option<NonZeroU32>,
    pub name: Rc<str>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<Rc<str>>,
    #[serde(default = "target_enabled_default", skip_serializing_if = "is_true")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub managed_muted: bool,
}

#[derive(Clone)]
pub(crate) struct TargetId {
    pub(crate) name: Rc<str>,
    pub(crate) pid: Option<u32>,
}

// 이미 지나간 항목은 다시 찾을 수 없으므로 키를 오름차순으로 한 번씩 조회
pub(super) fn ordered_target_lookup<'a>(
    targets: &'a [TargetProcess],
) -> impl FnMut((&str, Option<u32>)) -> Option<&'a TargetProcess> {
    let mut rows = targets.iter().peekable();
    move |key| {
        while rows.next_if(|row| row.identity() < key).is_some() {}
        rows.next_if(|row| row.identity() == key)
    }
}

// 이미 일시 중지한 등록에도 아직 음소거를 풀지 못한 세션이 있을 수 있음
#[cfg(windows)]
pub(crate) fn stopped_targets(
    previous: &[TargetProcess],
    current: &[TargetProcess],
) -> (Vec<TargetProcess>, Vec<TargetProcess>) {
    let mut lookup = ordered_target_lookup(current);
    let (mut removed, mut paused) = (Vec::new(), Vec::new());
    for row in previous {
        let matched = if previous.len() == 1 {
            current.find_target(row.identity())
        } else {
            lookup(row.identity())
        };
        match matched {
            None => removed.push(row.clone()),
            Some(current) if row.enabled && !current.enabled => paused.push(row.clone()),
            _ => {}
        }
    }
    (removed, paused)
}

impl TargetId {
    pub(crate) fn key(&self) -> (&str, Option<u32>) {
        (&self.name, self.pid)
    }

    pub(crate) fn matches_pid(&self, pid: u32) -> bool {
        self.pid.is_none_or(|registered| registered == pid)
    }
}

pub(crate) trait TargetLookup {
    fn search_target(&self, identity: (&str, Option<u32>)) -> Result<usize, usize>;
    fn find_target(&self, identity: (&str, Option<u32>)) -> Option<&TargetProcess>;
    fn recovery_targets(
        &self,
        name: &str,
        pid: Option<u32>,
        jointly_paused: bool,
    ) -> [Option<&TargetProcess>; 2] {
        let lookup = |id| {
            self.find_target((name, id))
                .filter(|t| t.enabled || t.managed_muted || jointly_paused)
        };
        [lookup(None), pid.and_then(|p| lookup(Some(p)))]
    }
    fn target_index(&self, identity: (&str, Option<u32>)) -> Option<usize> {
        self.search_target(identity).ok()
    }
    fn session_targets(&self, name: &str, pid: u32) -> [Option<usize>; 2];
}

impl TargetLookup for [TargetProcess] {
    fn session_targets(&self, name: &str, pid: u32) -> [Option<usize>; 2] {
        [None, Some(pid)].map(|pid| self.target_index((name, pid)))
    }

    fn find_target(&self, identity: (&str, Option<u32>)) -> Option<&TargetProcess> {
        Some(&self[self.target_index(identity)?])
    }

    fn search_target(&self, identity: (&str, Option<u32>)) -> Result<usize, usize> {
        self.binary_search_by(|target| target.identity().cmp(&identity))
    }
}

impl TargetProcess {
    pub(super) fn is_sanitized(&self) -> bool {
        self.pid != Some(0)
            && is_supported_target_process_name(&self.name)
            && self.note.as_deref().is_none_or(is_normalized_note)
    }

    pub(super) fn display_order_key(&self) -> u32 {
        self.display_order.map_or(u32::MAX, |rank| rank.get() - 1)
    }

    pub(crate) fn identity(&self) -> (&str, Option<u32>) {
        (&self.name, self.pid)
    }

    pub(crate) fn owned_identity(&self) -> TargetId {
        TargetId {
            name: self.name.clone(),
            pid: self.pid,
        }
    }

    #[cfg(windows)]
    pub(crate) fn same_registration(&self, other: &Self) -> bool {
        self.identity() == other.identity()
            && self.note == other.note
            && self.enabled == other.enabled
            && self.display_order == other.display_order
    }

    fn from_normalized(name: Rc<str>, pid: Option<u32>) -> Option<Self> {
        (pid != Some(0) && is_supported_normalized_target_process_name(&name)).then_some(Self {
            name,
            pid,
            note: None,
            enabled: true,
            display_order: None,
            managed_muted: false,
        })
    }

    #[cfg(test)]
    pub(crate) fn from_test_name(name: impl Into<String>, pid: Option<u32>) -> Option<Self> {
        let mut name = Rc::from(name.into());
        normalize_process_name(&mut name)?;
        Self::from_normalized(name, pid)
    }
    #[cfg(windows)]
    pub(crate) fn push_identity_into(&self, output: &mut String) {
        output.push_str(&self.name);
        if let Some(pid) = self.pid {
            push_pid_suffix(output, pid);
        }
    }
}

#[cfg(windows)]
pub(crate) fn push_pid_suffix(output: &mut String, pid: u32) {
    output.push_str(" (PID ");
    output.push_str(itoa::Buffer::new().format(pid));
    output.push(')');
}

const fn target_enabled_default() -> bool {
    true
}

fn is_true(value: &bool) -> bool {
    *value
}

pub(super) fn is_false(value: &bool) -> bool {
    !*value
}

impl AppConfig {
    #[cfg(test)]
    pub fn add_target(&mut self, name: impl Into<String>) -> bool {
        TargetProcess::from_test_name(name, None)
            .is_some_and(|target| self.add_target_process(target))
    }

    #[cfg(test)]
    pub fn add_pid_target(&mut self, name: impl Into<String>, pid: u32) -> bool {
        TargetProcess::from_test_name(name, Some(pid))
            .is_some_and(|target| self.add_target_process(target))
    }

    pub(crate) fn add_normalized_target(&mut self, name: Rc<str>, pid: Option<u32>) -> bool {
        debug_assert!(is_normalized_process_name(&name));
        TargetProcess::from_normalized(name, pid)
            .is_some_and(|target| self.add_target_process(target))
    }

    fn add_target_process(&mut self, mut target: TargetProcess) -> bool {
        debug_assert!(is_supported_target_process_name(&target.name));
        let Err(index) = self.targets.search_target(target.identity()) else {
            return false;
        };
        if let Some(neighbor) = self.targets[index.saturating_sub(1)..]
            .iter()
            .take(2)
            .find(|row| row.name == target.name)
        {
            target.name.clone_from(&neighbor.name);
        }
        target.display_order = self.next_display_rank();
        self.targets_mut().insert(index, target);
        true
    }

    pub fn remove_target_at(&mut self, index: usize) -> bool {
        if index >= self.targets.len() {
            return false;
        }
        self.targets_mut().remove(index);
        self.renumber_remaining_targets();
        true
    }

    #[cfg(windows)]
    pub(crate) fn remove_targets(&mut self, sorted: &[TargetProcess]) -> bool {
        if let [target] = sorted {
            return self
                .targets
                .target_index(target.identity())
                .is_some_and(|i| self.remove_target_at(i));
        }
        let mut lookup = ordered_target_lookup(sorted);
        let before = self.targets.len();
        self.targets_mut()
            .retain(|target| lookup(target.identity()).is_none());
        if self.targets.len() == before {
            return false;
        }
        self.renumber_remaining_targets();
        true
    }

    fn renumber_remaining_targets(&mut self) {
        if self.custom_target_order {
            self.set_target_display_order(self.target_display_order());
        }
    }

    #[cfg(test)]
    pub(crate) fn set_target_note_at(&mut self, index: usize, text: &str) -> bool {
        self.set_normalized_note_at(index, &normalize_target_note(text).as_deref().map(Rc::from))
    }

    pub(crate) fn set_normalized_note_at(&mut self, index: usize, note: &Option<Rc<str>>) -> bool {
        if self.targets.get(index).is_none_or(|t| t.note == *note) {
            return false;
        }
        self.targets_mut()[index].note.clone_from(note);
        true
    }
    pub(crate) fn set_target_enabled_at(&mut self, index: usize, enabled: bool) -> bool {
        if self
            .targets
            .get(index)
            .is_none_or(|target| target.enabled == enabled)
        {
            return false;
        }
        self.targets_mut()[index].enabled = enabled;
        true
    }
    pub(crate) fn contains_normalized_target(&self, identity: (&str, Option<u32>)) -> bool {
        debug_assert!(is_normalized_process_name(identity.0));
        self.targets.search_target(identity).is_ok()
    }

    pub fn deduplicate_targets(&mut self) {
        let targets = self.targets_mut();
        targets.retain_mut(|target| {
            if target.pid == Some(0) {
                return false;
            }
            if !normalize_process_name(&mut target.name)
                .is_some_and(is_supported_normalized_target_process_name)
            {
                return false;
            }
            if let Some(note) = &target.note {
                match normalize_target_note(note) {
                    Some(std::borrow::Cow::Borrowed(_)) => {}
                    normalized => target.note = normalized.as_deref().map(Rc::from),
                }
            }
            true
        });
        targets.sort_by(|a, b| a.identity().cmp(&b.identity()));
        targets.dedup_by(|target, previous| {
            if previous.name != target.name {
                return false;
            }
            if previous.pid != target.pid {
                target.name.clone_from(&previous.name);
                return false;
            }
            previous.enabled |= target.enabled;
            previous.managed_muted |= target.managed_muted;
            previous.display_order = previous.display_order.or(target.display_order);
            if previous.note.is_none() {
                previous.note = target.note.take();
            }
            true
        });
    }
}

#[cfg(test)]
mod tests;
