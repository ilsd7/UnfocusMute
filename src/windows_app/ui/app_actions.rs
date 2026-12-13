use super::Reload;
use super::constants::*;
use super::issues::IssueContext;
use super::message_dialog::IssueDialogResult;
use super::settings_window::prompt_settings;
use super::single_instance::show_main_window;
use super::state::StatusIssue;
use super::target_note_prompt::prompt_target_note;
use super::targets::TargetContextMenuRequest;
use super::theme::resolve_theme;
use super::tray::TrayMenuRequest;
use super::win32::Command;
use super::{AppWindow, InfoDialogRequest, ProcessListSource, TargetNoteDialogRequest, win32};
use crate::config::{PreferenceUpdate, Preferences};
use crate::windows_app::error::Result;
use std::cell::RefCell;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyWindow, EN_CHANGE, EN_KILLFOCUS, EN_SETFOCUS, LBN_DBLCLK, SW_HIDE, ShowWindow,
};

pub(super) enum MainWindowAction {
    OpenSettings,
    EditTargetNote(TargetNoteDialogRequest),
    ShowIssues(u16),
    ShowInfo(InfoDialogRequest),
    ShowTrayMenu(TrayMenuRequest),
    ShowTargetContextMenu(TargetContextMenuRequest),
    ShowMainWindow,
    HideToTray,
    Close,
}

pub(super) fn execute_main_window_action(state: &RefCell<AppWindow>, action: MainWindowAction) {
    use MainWindowAction::*;
    match action {
        OpenSettings => {
            let (parent, resources, initial) = {
                let app = state.borrow();
                (app.hwnd, app.resources, Preferences::from(&app.config))
            };
            let result = unsafe {
                prompt_settings(parent, resources, initial, |updates| {
                    let mut app = state.borrow_mut();
                    if !app.runtime.live.ending() {
                        for update in updates {
                            app.apply_settings_update(update);
                        }
                    }
                    Preferences::from(&app.config)
                })
            };
            state.borrow_mut().settings_window_open = false;
            report_dialog_error(state, "settings-window-failed", result);
        }
        EditTargetNote(request) => {
            let result = unsafe {
                prompt_target_note(&request, |note| {
                    let mut app = state.borrow_mut();
                    if app.runtime.live.ending() {
                        Ok(())
                    } else {
                        app.save_target_note(&request, note)
                    }
                })
            };
            report_dialog_error(state, "target-note-window-failed", result);
        }
        ShowIssues(issues) => show_issues(state, issues),
        ShowInfo(info) => info.show(),
        ShowTrayMenu(menu) => {
            let next = menu
                .show()
                .filter(|_| !state.borrow().runtime.live.ending())
                .and_then(|id| {
                    state.borrow_mut().command(Command {
                        id,
                        notification: 0,
                        source: HWND::default(),
                    })
                });
            if let Some(next) = next {
                execute_main_window_action(state, next);
            }
        }
        ShowTargetContextMenu(menu) => {
            if let Some(id) = menu.show() {
                let note = menu.apply(&mut state.borrow_mut(), id);
                if let Some(request) = note {
                    execute_main_window_action(state, EditTargetNote(request));
                }
            }
        }
        MainWindowAction::ShowMainWindow => {
            let hwnd = state.borrow().hwnd;
            show_main_window(hwnd);
        }
        MainWindowAction::HideToTray => {
            let hwnd = state.borrow().hwnd;
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
        }
        MainWindowAction::Close => {
            let warning = state.borrow_mut().prepare_for_destroy();
            let hwnd = state.borrow().hwnd;
            if let Some(warning) = warning
                && !state.borrow().runtime.live.ending()
            {
                warning.report();
            }
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
        }
    }
}

fn report_dialog_error(state: &RefCell<AppWindow>, code: &'static str, result: Result<()>) {
    let Err(error) = result else { return };
    let app = state.borrow();
    if !app.runtime.live.ending() {
        let warning = app.action_failed_request(code, Some(error.into_owned()));
        drop(app);
        warning.report();
    }
}

fn show_issues(state: &RefCell<AppWindow>, visible_at_open: u16) {
    for issue in StatusIssue::in_mask(visible_at_open) {
        let request = {
            let app = state.borrow();
            if app.issues.visible_mask() & issue.bit() == 0 {
                continue;
            }
            app.issue_message_request(issue, IssueContext::Monitoring)
        };
        match request.report() {
            IssueDialogResult::Dismissed => break,
            IssueDialogResult::Acknowledged => state.borrow_mut().acknowledge_issue(issue),
            IssueDialogResult::Ignored => {
                let notice = state.borrow_mut().ignore_issue(issue);
                if let Some(notice) = notice {
                    notice.show();
                }
            }
        }
    }
}

impl AppWindow {
    fn apply_settings_update(&mut self, update: PreferenceUpdate) {
        self.reload_config(Reload::IfChanged);
        if !self.save_config_edit(|config| update.apply_to(config)) {
            return;
        }
        if let PreferenceUpdate::Theme(theme) = update {
            self.apply_resolved_theme(resolve_theme(theme));
        }
        if matches!(update, PreferenceUpdate::Language(_)) {
            self.refresh_text();
        } else {
            self.update_status();
        }
    }

    pub(super) fn command(&mut self, command: Command) -> Option<MainWindowAction> {
        let Command {
            id,
            notification,
            source,
        } = command;
        if self.is_process_results_window(source) {
            return None;
        }
        // 검색란에서 목록으로 포커스를 옮겨도 Ctrl이나 Shift로 기존 선택을 이어갈 수 있게 함
        if id != ID_TARGETS && !(id == ID_RUNNING && notification == EN_KILLFOCUS as u16) {
            self.clear_target_selection();
        }
        if !matches!(id, ID_RUNNING | ID_PROCESS_SEARCH_TOGGLE | ID_ADD_SELECTED) {
            self.hide_process_results();
        }

        match id {
            ID_SHOW => return Some(MainWindowAction::ShowMainWindow),
            ID_ADD_SELECTED => self.add_process_picker_target(),
            ID_PROCESS_SOURCE => {
                let index = self.search.scope.as_mut()?.selection_change(notification)?;
                self.set_process_list_source(if index == 0 {
                    ProcessListSource::AudioSessions
                } else {
                    ProcessListSource::AllProcesses
                });
            }
            ID_TOGGLE_PROCESS_DETAILS => {
                self.set_process_details(win32::is_checked(self.controls.pid_toggle))
            }
            ID_PID_DETAILS_HELP => return Some(self.pid_details_help_action()),
            ID_RUNNING if notification == EN_CHANGE as u16 => {
                self.search_running_processes(true);
            }
            ID_RUNNING if notification == EN_SETFOCUS as u16 => {
                self.refresh_processes_if_stale(super::process_search::ProcessRead::Requested);
            }
            ID_PROCESS_SEARCH_TOGGLE => self.toggle_process_results(),
            ID_SETTINGS => {
                self.settings_window_open = true;
                return Some(MainWindowAction::OpenSettings);
            }
            ID_ISSUE_DETAILS => return self.issue_details_action(),
            ID_STATUS | ID_PAUSE => self.toggle_pause(),
            ID_HIDE => {
                return self
                    .prepare_hide_to_tray()
                    .then_some(MainWindowAction::HideToTray);
            }
            ID_QUIT => return Some(MainWindowAction::Close),
            ID_TARGETS if notification == LBN_DBLCLK as u16 => {
                return self
                    .prepare_selected_target_note_dialog()
                    .map(MainWindowAction::EditTargetNote);
            }
            _ => {}
        }
        None
    }
}
