#![cfg_attr(not(windows), allow(dead_code))]

use crate::config::{TargetLookup, TargetProcess};

// 파일명은 이미 정렬된 등록 목록에서 검색. PID 사전 필터에는 번호만 보관
#[derive(Default)]
pub(crate) struct TargetRules {
    by_name: bool,
    pids: Vec<u32>,
}

fn enabled_rules(targets: &[TargetProcess]) -> impl Iterator<Item = (&str, Option<u32>)> {
    targets
        .iter()
        .filter(|t| t.enabled)
        .map(TargetProcess::identity)
}

impl TargetRules {
    pub(crate) fn new(targets: &[TargetProcess]) -> Self {
        let mut rules = Self::default();
        for (_, pid) in enabled_rules(targets) {
            match pid {
                None => rules.by_name = true,
                Some(pid) => rules.pids.push(pid),
            }
        }
        rules.pids.sort_unstable();
        rules.pids.dedup();
        rules
    }

    pub(crate) fn update(&mut self, previous: &[TargetProcess], current: &[TargetProcess]) -> bool {
        // 표시 순서를 바꿔도 등록 목록은 파일명과 PID 순이라 그대로 비교 가능
        if enabled_rules(previous).eq(enabled_rules(current)) {
            return false;
        }
        *self = Self::new(current);
        true
    }

    pub(crate) fn is_empty(&self) -> bool {
        !self.by_name && self.pids.is_empty()
    }

    pub(crate) fn needs_all_session_process_names(&self) -> bool {
        self.by_name
    }

    pub(crate) fn has_pid_target(&self, pid: u32) -> bool {
        self.pids.binary_search(&pid).is_ok()
    }

    pub(crate) fn matches(&self, targets: &[TargetProcess], name: &str, pid: u32) -> bool {
        let enabled = |id| targets.find_target((name, id)).is_some_and(|t| t.enabled);
        (self.by_name && enabled(None)) || (self.has_pid_target(pid) && enabled(Some(pid)))
    }
}

impl Default for &TargetRules {
    fn default() -> Self {
        const EMPTY: &TargetRules = &TargetRules {
            by_name: false,
            pids: Vec::new(),
        };
        EMPTY
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Foreground<'a> {
    pub(crate) pid: Option<u32>,
    pub(crate) name: Option<&'a str>,
}

impl Foreground<'_> {
    pub(crate) fn matches(self, name: &str, pid: u32) -> bool {
        // 같은 앱에서도 창과 오디오를 맡는 프로세스가 다를 수 있음
        self.pid == Some(pid) || self.name == Some(name)
    }
}

#[derive(Default)]
pub(crate) struct MutePlanner<'a> {
    pub(crate) targets: &'a TargetRules,
    pub(crate) registrations: &'a [TargetProcess],
    pub(crate) foreground: Foreground<'a>,
}

impl MutePlanner<'_> {
    pub(crate) fn monitors(&self, name: &str, pid: u32) -> bool {
        self.targets.matches(self.registrations, name, pid)
    }
}

#[cfg(test)]
mod tests {
    use crate::config::TargetLookup;
    use crate::fixtures::{pid_target, target};

    use super::*;

    #[track_caller]
    fn check_index(rules: &TargetRules, targets: &[TargetProcess]) {
        let active = || targets.iter().filter(|t| t.enabled);
        assert_eq!(rules.is_empty(), active().next().is_none());
        assert_eq!(
            rules.needs_all_session_process_names(),
            active().any(|t| t.pid.is_none())
        );
        for pid in [7, 10, 20, 21, 30, 42] {
            assert_eq!(
                rules.has_pid_target(pid),
                active().any(|t| t.pid == Some(pid))
            );
            for name in [
                "chat.exe",
                "first.exe",
                "game.exe",
                "reused.exe",
                "second.exe",
                "z-missing.exe",
            ] {
                let expected =
                    active().any(|t| t.name.as_ref() == name && t.pid.is_none_or(|id| id == pid));
                assert_eq!(
                    rules.matches(targets, name, pid),
                    expected,
                    "{name} ({pid})"
                );
                assert_eq!(
                    targets.session_targets(name, pid),
                    [None, Some(pid)]
                        .map(|id| targets.iter().position(|t| t.identity() == (name, id))),
                );
            }
        }
    }

    #[test]
    fn prefilter_and_lookup_agree_for_every_combination_of_enabled_rules() {
        check_index(&TargetRules::default(), &[]);
        let mut targets = [
            pid_target("chat.exe", 20),
            pid_target("first.exe", 10),
            target("second.exe"),
            pid_target("second.exe", 10),
            pid_target("second.exe", 30),
        ];
        for mask in 0..1 << targets.len() {
            for (i, target) in targets.iter_mut().enumerate() {
                target.enabled = mask & (1 << i) != 0;
            }
            check_index(&TargetRules::new(&targets), &targets);
        }
    }

    #[test]
    fn matcher_ignores_metadata_and_disabled_registrations() {
        let active = [target("game.exe")];
        let mut edited = target("game.exe");
        edited.note = Some("main".into());
        edited.managed_muted = true;
        let mut disabled = target("chat.exe");
        disabled.enabled = false;
        let changed = [disabled, edited];
        let mut matcher = TargetRules::new(&active);
        assert!(!matcher.update(&active, &changed));
        assert!(!matcher.update(&changed, &active));
        assert!(matcher.matches(&active, "game.exe", 7));
    }

    #[test]
    fn matcher_follows_filename_pid_and_enabled_changes() {
        let game = [target("game.exe")];
        let chat = [target("chat.exe")];
        let pid = [pid_target("chat.exe", 42)];
        let mut paused = pid.clone();
        paused[0].enabled = false;
        let mut matcher = TargetRules::new(&game);
        for &[before, after] in [&game, &chat, &pid, &paused, &pid].array_windows() {
            assert!(matcher.update(before, after));
            check_index(&matcher, after);
        }
    }

    #[test]
    fn foreground_sessions_match_the_window_by_pid_or_filename() {
        let window = Foreground {
            pid: Some(10),
            name: Some("browser.exe"),
        };
        assert!(window.matches("browser.exe", 20));
        assert!(!window.matches("other.exe", 20));
        let unnamed = Foreground {
            pid: Some(20),
            name: None,
        };
        assert!(unnamed.matches("browser.exe", 20));
        assert!(!unnamed.matches("browser.exe", 10));
    }
}
