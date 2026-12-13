use super::IssueDialogContent;

pub(in super::super) type ConfigFailure = (StatusIssue, String);

#[derive(Default)]
pub(in super::super) struct IssueState {
    flags: u16,
    ignored: u16,
    details: Option<Box<[Option<String>; STATUS_ISSUE_PRIORITY_ORDER.len()]>>,
}

impl IssueState {
    pub(in super::super) fn detail(&self, issue: StatusIssue) -> Option<&str> {
        self.details.as_ref()?[issue as usize].as_deref()
    }

    pub(in super::super) fn record_detail(
        &mut self,
        issue: StatusIssue,
        detail: impl Into<String>,
    ) {
        let detail = detail.into();
        self.details.get_or_insert_default()[issue as usize] = match detail.trim() {
            "" => None,
            text if text.len() == detail.len() => Some(detail),
            text => Some(text.to_owned()),
        };
    }

    pub(in super::super) fn set_with_detail(
        &mut self,
        issue: StatusIssue,
        detail: impl Into<String>,
    ) -> bool {
        self.record_detail(issue, detail);
        self.set(issue)
    }

    pub(in super::super) fn set(&mut self, issue: StatusIssue) -> bool {
        self.update(0, issue.bit())
    }
    pub(in super::super) fn clear(&mut self, issue: StatusIssue) -> bool {
        self.clear_mask(issue.bit())
    }
    pub(in super::super) fn clear_mask(&mut self, mask: u16) -> bool {
        self.update(mask, 0)
    }
    fn update(&mut self, clear: u16, set: u16) -> bool {
        if let Some(details) = &mut self.details {
            for issue in StatusIssue::in_mask(clear) {
                details[issue as usize] = None;
            }
        }
        let before = self.visible();
        self.flags = (self.flags & !clear) | set;
        self.visible() != before
    }

    pub(in super::super) fn contains(&self, issue: StatusIssue) -> bool {
        self.flags & issue.bit() != 0
    }

    pub(in super::super) fn ignore(&mut self, issue: StatusIssue) -> Option<bool> {
        if !issue.can_ignore() || !self.contains(issue) {
            return None;
        }

        let changed = self.visible() == Some(issue);
        self.ignored |= issue.bit();
        Some(changed)
    }

    pub(in super::super) fn visible(&self) -> Option<StatusIssue> {
        StatusIssue::in_mask(self.visible_mask()).next()
    }

    pub(in super::super) fn visible_mask(&self) -> u16 {
        self.flags & !self.ignored
    }

    pub(in super::super) fn config_load_failed(&self) -> bool {
        self.flags & StatusIssue::CONFIG_READ_ERRORS != 0
    }

    pub(in super::super) fn record_config_error(&mut self, (issue, detail): ConfigFailure) -> bool {
        self.record_detail(issue, detail);
        self.update(StatusIssue::CONFIG_ERRORS & !issue.bit(), issue.bit())
    }

    pub(in super::super) fn requires_attention(&self) -> bool {
        self.visible_mask() & !StatusIssue::IGNORABLE != 0
    }
}

macro_rules! status_issues {
    (@help $s:ident, $help:ident) => { Some($s.$help()) };
    (@help $s:ident) => { None };
    ($($issue:ident => ($code:literal, $title:ident $(, $help:ident)?)),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        #[repr(u8)]
        pub(in super::super) enum StatusIssue { $($issue,)+ }

        pub(in super::super) const STATUS_ISSUE_PRIORITY_ORDER: [StatusIssue; 14] = [$(StatusIssue::$issue,)+];

        impl StatusIssue {
            pub(in super::super) fn message(self, s: &'static crate::i18n::Strings) -> IssueDialogContent<'static> {
                let (code, summary, explanation) = match self {
                    $(Self::$issue => ($code, s.$title(), status_issues!(@help s $(, $help)?)),)+
                };
                IssueDialogContent {
                    title: s.status_issue(),
                    summary,
                    explanation,
                    detail: None,
                    diagnostic_code: Some(code),
                    allow_ignore: self.can_ignore(),
                }
            }
        }
    };
}

// 오류가 여러 개면 먼저 선언된 항목을 메인 창에 표시
status_issues! {
    AudioUnavailable => ("audio-unavailable", audio_unavailable, audio_unavailable_explanation),
    AudioUpdateFailed => ("audio-update-failed", audio_update_failed, audio_update_failed_explanation),
    MuteRestoreIncomplete => ("mute-restore-incomplete", mute_restore_incomplete, mute_restore_help),
    TimerSetupFailed => ("timer-setup-failed", timer_setup_failed, timer_setup_failed_explanation),
    ForegroundHookUnavailable => ("foreground-hook-unavailable", foreground_hook_failed, foreground_hook_failed_explanation),
    ConfigUnsupported => ("config-unsupported", config_unsupported, config_unsupported_explanation),
    ConfigInvalid => ("config-invalid", config_invalid, config_load_failed_explanation),
    ConfigLoadFailed => ("config-load-failed", config_load_failed, config_load_failed_explanation),
    ConfigSaveFailed => ("config-save-failed", config_save_failed, config_save_failed_explanation),
    ConfigRecovered => ("config-recovered", config_recovered, config_recovered_explanation),
    ConfigRestored => ("config-restored", config_restored, config_restored_explanation),
    ProcessListUnavailable => ("process-list-refresh-failed", process_list_unavailable, action_failed_explanation),
    StartupUpdateFailed => ("startup-update-failed", startup_update_failed, startup_update_failed_explanation),
    TrayIconUnavailable => ("tray-icon-unavailable", tray_icon_unavailable, tray_icon_unavailable_explanation),
}

impl StatusIssue {
    pub(in super::super) const CONFIG_READ_ERRORS: u16 =
        Self::ConfigLoadFailed.bit() | Self::ConfigInvalid.bit() | Self::ConfigUnsupported.bit();
    pub(in super::super) const CONFIG_ERRORS: u16 =
        Self::CONFIG_READ_ERRORS | Self::ConfigSaveFailed.bit();
    const IGNORABLE: u16 = Self::ProcessListUnavailable.bit()
        | Self::StartupUpdateFailed.bit()
        | Self::TrayIconUnavailable.bit();

    pub(in super::super) fn config_read_failure(error: &std::io::Error) -> ConfigFailure {
        use std::io::ErrorKind;
        let issue = match error.kind() {
            ErrorKind::InvalidData | ErrorKind::FileTooLarge => Self::ConfigInvalid,
            ErrorKind::Unsupported => Self::ConfigUnsupported,
            _ => Self::ConfigLoadFailed,
        };
        (issue, error.to_string())
    }

    pub(in super::super) const fn bit(self) -> u16 {
        1 << self as u8
    }

    pub(in super::super) fn in_mask(mut mask: u16) -> impl Iterator<Item = Self> {
        std::iter::from_fn(move || {
            let issue = *STATUS_ISSUE_PRIORITY_ORDER.get(mask.trailing_zeros() as usize)?;
            mask &= mask - 1;
            Some(issue)
        })
    }

    pub(in super::super) fn can_ignore(self) -> bool {
        Self::IGNORABLE & self.bit() != 0
    }

    pub(in super::super) fn clears_on_acknowledge(self, save_pending: bool) -> bool {
        matches!(
            self,
            Self::ConfigRecovered | Self::ConfigRestored | Self::MuteRestoreIncomplete
        ) || (self == Self::ConfigSaveFailed && !save_pending)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use StatusIssue::*;

    fn active(issues: impl IntoIterator<Item = StatusIssue>) -> IssueState {
        let mut state = IssueState::default();
        for issue in issues {
            state.set(issue);
        }
        state
    }

    #[test]
    fn config_errors_show_the_current_cause_without_calling_a_failed_write_invalid() {
        use std::io::ErrorKind;
        let mut issues = IssueState::default();
        for (kind, expected) in [
            (ErrorKind::InvalidData, ConfigInvalid),
            (ErrorKind::FileTooLarge, ConfigInvalid),
            (ErrorKind::Unsupported, ConfigUnsupported),
            (ErrorKind::PermissionDenied, ConfigLoadFailed),
        ] {
            issues.record_config_error(StatusIssue::config_read_failure(&std::io::Error::from(
                kind,
            )));
            assert_eq!(
                StatusIssue::in_mask(issues.visible_mask()).collect::<Vec<_>>(),
                [expected]
            );
            assert!(issues.config_load_failed());
        }
        issues.record_config_error((ConfigSaveFailed, "edit rejected".into()));
        assert_eq!(
            StatusIssue::in_mask(issues.visible_mask()).collect::<Vec<_>>(),
            [ConfigSaveFailed]
        );
        assert!(!issues.config_load_failed());
    }

    #[test]
    fn details_are_trimmed_and_cleared_independently_of_the_active_flags() {
        let mut issues = active([AudioUnavailable]);
        assert!(!issues.set_with_detail(ConfigLoadFailed, " recovery "));
        assert!(issues.contains(AudioUnavailable) && issues.contains(ConfigLoadFailed));
        assert!(!issues.contains(ConfigSaveFailed));
        assert_eq!(issues.visible(), Some(AudioUnavailable));
        assert_eq!(issues.detail(ConfigLoadFailed), Some("recovery"));

        let long = "x".repeat(10_000);
        for (input, expected) in [
            ("core audio failed", Some("core audio failed")),
            ("  ", None),
            (long.as_str(), Some(long.as_str())),
        ] {
            issues.record_detail(AudioUnavailable, input);
            assert_eq!(issues.detail(AudioUnavailable), expected);
        }
        assert_eq!(issues.detail(ConfigSaveFailed), None);
        issues.record_detail(ConfigSaveFailed, "config");
        assert!(!issues.contains(ConfigSaveFailed));
        issues.clear_mask(AudioUnavailable.bit());
        assert_eq!(issues.detail(AudioUnavailable), None);
        assert_eq!(issues.detail(ConfigSaveFailed), Some("config"));
    }

    #[test]
    fn visible_issues_follow_priority_as_warnings_are_cleared() {
        assert!(StatusIssue::in_mask(u16::MAX).eq(STATUS_ISSUE_PRIORITY_ORDER));
        let mut issues = active([
            ConfigRecovered,
            TrayIconUnavailable,
            ConfigSaveFailed,
            AudioUnavailable,
        ]);
        assert_eq!(issues.ignore(TrayIconUnavailable), Some(false));
        for first in [AudioUnavailable, ConfigSaveFailed, ConfigRecovered] {
            assert_eq!(issues.visible(), Some(first));
            assert!(issues.requires_attention());
            assert_eq!(issues.ignore(first), None);
            assert!(issues.clear(first));
        }
        assert!(!issues.requires_attention() && issues.visible().is_none());
    }

    #[test]
    fn ignoring_a_warning_preserves_its_flag_and_the_next_warning() {
        let mut issues = active([StartupUpdateFailed, TrayIconUnavailable]);
        assert_eq!(issues.ignore(StartupUpdateFailed), Some(true));
        assert!(issues.contains(StartupUpdateFailed));
        assert_eq!(issues.visible(), Some(TrayIconUnavailable));
        assert!(!issues.requires_attention());
        issues.clear(StartupUpdateFailed);
        issues.set(StartupUpdateFailed);
        issues.clear(TrayIconUnavailable);
        assert_eq!(issues.visible(), None);
        issues.set(ConfigRecovered);
        assert!(issues.requires_attention());
    }

    #[test]
    fn one_time_notices_clear_on_acknowledgement() {
        for issue in STATUS_ISSUE_PRIORITY_ORDER {
            assert_eq!(
                issue.clears_on_acknowledge(true),
                matches!(
                    issue,
                    ConfigRecovered | ConfigRestored | MuteRestoreIncomplete
                )
            );
        }
        assert!(ConfigSaveFailed.clears_on_acknowledge(false));
        assert!(!ConfigInvalid.clears_on_acknowledge(false));
    }
}
