use super::message_dialog::{DialogOwner, IssueDialogContent, IssueDialogResult};
use super::state::{StatusIssue, StatusSnapshot};
use super::win32::set_text;
use super::{AppWindow, MainWindowAction};
use crate::i18n::APP_TITLE;

pub(super) struct IssueDialogRequest {
    owner: DialogOwner,
    content: IssueDialogContent<'static>,
}

pub(super) enum IssueContext {
    Monitoring,
    Exit,
}

pub(super) struct InfoDialogRequest {
    pub(super) owner: DialogOwner,
    pub(super) title: &'static str,
    pub(super) body: &'static str,
}

impl IssueDialogRequest {
    pub(super) fn report(self) -> IssueDialogResult {
        self.owner.report(&self.content)
    }
}

impl InfoDialogRequest {
    pub(super) fn show(self) {
        let _ = self.owner.info(self.title, self.body);
    }
}

impl AppWindow {
    pub(super) fn status_snapshot(&self) -> StatusSnapshot {
        StatusSnapshot {
            paused: self.runtime.paused,
            issue: self.issues.visible(),
            muted_count: self.target_list.muted_count,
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
        match self.last_status {
            Some(last) if last == snapshot => return,
            Some(last) if last.paused == snapshot.paused && last.issue == snapshot.issue => {}
            _ => {
                let (status, issue) = snapshot.header_labels(self.strings);
                self.status_display_text = issue.unwrap_or(status);
                set_text(self.controls.status, status);
                set_text(self.controls.issue_message, issue.unwrap_or(""));
                self.layout_header(issue.is_some());
                self.redraw_header();
            }
        }
        self.last_status = Some(snapshot);
        if self.runtime.active() {
            self.publish_tray_tip(snapshot);
        }
    }

    pub(super) fn refresh_changed_issue(&mut self, changed: bool) {
        if changed {
            self.last_status = None;
            self.update_status();
        }
    }

    pub(super) fn set_issue(&mut self, issue: StatusIssue) {
        let changed = self.issues.set(issue);
        self.refresh_changed_issue(changed);
    }

    pub(super) fn set_issue_with_detail(&mut self, issue: StatusIssue, detail: impl Into<String>) {
        let changed = self.issues.set_with_detail(issue, detail);
        self.refresh_changed_issue(changed);
    }

    pub(super) fn report_issue(
        &mut self,
        issue: StatusIssue,
        detail: Option<impl Into<String>>,
    ) -> Option<StatusIssue> {
        if let Some(detail) = detail {
            self.set_issue_with_detail(issue, detail);
            Some(issue)
        } else {
            self.clear_issue(issue);
            None
        }
    }

    pub(super) fn clear_issue(&mut self, issue: StatusIssue) {
        self.clear_issues(issue.bit());
    }

    pub(super) fn clear_issues(&mut self, mask: u16) {
        let changed = self.issues.clear_mask(mask);
        self.refresh_changed_issue(changed);
    }

    pub(super) fn issue_details_action(&self) -> Option<MainWindowAction> {
        let visible = self.issues.visible_mask();
        (visible != 0).then_some(MainWindowAction::ShowIssues(visible))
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
                message.code = "exit-restore-failed";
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
        IssueDialogRequest {
            owner: self.dialog_owner(),
            content: IssueDialogContent {
                title: self.strings.status_issue(),
                summary: message.summary,
                explanation: message.explanation,
                detail: self.issues.detail(issue).map(|text| text.to_owned().into()),
                diagnostic_code: Some(message.code),
                allow_ignore: issue.can_ignore(),
            },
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
            self.clear_issue(issue);
        }
    }

    pub(super) fn ignore_issue(&mut self, issue: StatusIssue) -> Option<InfoDialogRequest> {
        let changed = self.issues.ignore(issue)?;
        self.refresh_changed_issue(changed);
        Some(InfoDialogRequest {
            owner: self.dialog_owner(),
            title: APP_TITLE,
            body: self.strings.issue_ignored_explanation(),
        })
    }
}
