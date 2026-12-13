mod issues;
mod text;

use super::AppWindow;
use super::message_dialog::{DialogOwner, IssueDialogContent, IssueDialogResult};
#[cfg(test)]
pub(super) use issues::STATUS_ISSUE_PRIORITY_ORDER;
pub(super) use issues::{ConfigFailure, IssueState, StatusIssue};
pub(super) use text::{StatusDisplay, StatusSnapshot, pause_action};

use super::win32::set_text;

pub(super) struct IssueDialogRequest {
    owner: DialogOwner,
    content: IssueDialogContent<'static>,
}

pub(super) enum IssueContext {
    Monitoring,
    Exit,
}

impl IssueDialogRequest {
    pub(super) fn report(self) -> IssueDialogResult {
        self.owner.report(&self.content)
    }
}

impl AppWindow {
    pub(super) fn status_snapshot(&self) -> StatusSnapshot {
        StatusSnapshot {
            paused: self.runtime.paused,
            issue: self.issues.visible(),
            muted_count: self.runtime.recovery.confirmed().len(),
        }
    }

    pub(super) fn dialog_owner(&self) -> DialogOwner {
        DialogOwner {
            hwnd: self.hwnd,
            resources: self.resources,
            language: self.config.language,
            theme: self.config.theme,
        }
    }

    pub(super) fn update_status(&mut self) {
        if self.runtime.live.ending() {
            return;
        }
        let snapshot = self.status_snapshot();
        match self.status.last {
            Some(last) if last == snapshot => return,
            Some(last) if last.paused == snapshot.paused && last.issue == snapshot.issue => {}
            _ => {
                let (status, issue) = snapshot.header_labels(self.strings);
                self.status.header = issue.unwrap_or(status);
                set_text(self.header.status, status);
                set_text(self.header.issue_message, issue.unwrap_or(""));
                self.layout_header(issue.is_some());
                self.redraw_header();
            }
        }
        self.status.last = Some(snapshot);
        if self.runtime.active() {
            self.publish_tray_tip(snapshot);
        }
    }

    fn refresh_changed_issue(&mut self, changed: bool) {
        if changed {
            self.update_status();
        }
    }

    pub(super) fn report_issue(
        &mut self,
        issue: StatusIssue,
        detail: Option<impl Into<String>>,
    ) -> Option<StatusIssue> {
        let (changed, active) = match detail {
            Some(text) => (self.issues.set_with_detail(issue, text), Some(issue)),
            None => (self.issues.clear(issue), None),
        };
        self.refresh_changed_issue(changed);
        active
    }

    pub(super) fn record_config_error(&mut self, failure: ConfigFailure) {
        let changed = self.issues.record_config_error(failure);
        self.refresh_changed_issue(changed);
    }

    pub(super) fn clear_issues(&mut self, mask: u16) {
        let changed = self.issues.clear_mask(mask);
        self.refresh_changed_issue(changed);
    }

    pub(super) fn issue_message_request(
        &self,
        issue: StatusIssue,
        context: IssueContext,
    ) -> IssueDialogRequest {
        let mut message = issue.message(self.strings);
        message.explanation = match (context, issue) {
            (
                IssueContext::Exit,
                StatusIssue::AudioUnavailable | StatusIssue::AudioUpdateFailed,
            ) => {
                message.diagnostic_code = Some("exit-restore-failed");
                message.summary = self.strings.mute_restore_incomplete();
                Some(self.strings.mute_restore_help())
            }
            (IssueContext::Exit, StatusIssue::ConfigInvalid | StatusIssue::ConfigLoadFailed) => {
                Some(self.strings.config_save_failed_explanation())
            }
            (_, StatusIssue::ConfigInvalid | StatusIssue::ConfigLoadFailed)
                if self.config_store.awaiting_initial_load =>
            {
                Some(self.strings.config_waiting_explanation())
            }
            (_, StatusIssue::ConfigSaveFailed) if self.config_store.pending.is_none() => None,
            _ => message.explanation,
        };
        message.detail = self.issues.detail(issue).map(|text| text.to_owned().into());
        IssueDialogRequest {
            owner: self.dialog_owner(),
            content: message,
        }
    }

    pub(super) fn action_failed_request(
        &self,
        diagnostic_code: &'static str,
        detail: Option<String>,
    ) -> IssueDialogRequest {
        IssueDialogRequest {
            owner: self.dialog_owner(),
            content: IssueDialogContent {
                title: self.strings.status_issue(),
                summary: self.strings.action_failed(),
                explanation: Some(self.strings.action_failed_explanation()),
                detail: detail.map(Into::into),
                diagnostic_code: Some(diagnostic_code),
                allow_ignore: false,
            },
        }
    }

    pub(super) fn acknowledge_issue(&mut self, issue: StatusIssue) {
        if issue.clears_on_acknowledge(self.config_store.pending.is_some()) {
            self.clear_issues(issue.bit());
        }
    }

    pub(super) fn ignore_issue(&mut self, issue: StatusIssue) -> Option<DialogOwner> {
        let changed = self.issues.ignore(issue)?;
        self.refresh_changed_issue(changed);
        Some(self.dialog_owner())
    }
}
