use super::Reload;
use super::message_dialog::IssueDialogResult;
use super::prelude::*;
use super::settings_window::prompt_settings;
use super::single_instance::show_main_window;
use super::status::IssueContext;
use super::status::StatusIssue;
use super::target_note_prompt::prompt_target_note;
use super::targets::TargetContextMenuRequest;
use super::theme::resolve_theme;
use super::{AppWindow, ProcessSource};
use crate::config::{PreferenceUpdate, Preferences, TargetProcess};
use std::cell::RefCell;

pub(super) enum Action {
    OpenSettings,
    EditTargetNote(Vec<TargetProcess>),
    ShowIssues(u16),
    ShowPidHelp,
    ShowTrayMenu,
    ShowTargetContextMenu(TargetContextMenuRequest),
    RefreshTheme,
    ShowProcessResults(std::rc::Rc<super::search_picker::SearchPicker>),
    ShowMainWindow,
    HideToTray,
    Close,
}

// 메뉴나 대화상자가 창 메시지를 다시 보낼 수 있어 AppWindow를 빌린 참조를 놓은 뒤 실행
impl Action {
    pub(super) fn run(self, hwnd: HWND, state: &RefCell<AppWindow>) {
        use Action::*;
        match self {
            OpenSettings => {
                let (resources, initial) = {
                    let app = state.borrow();
                    (app.resources, Preferences::from(&app.config))
                };
                let result = prompt_settings(hwnd, resources, initial, |updates| {
                    let mut app = state.borrow_mut();
                    if !app.runtime.live.ending() {
                        for update in updates {
                            app.apply_settings_update(update);
                        }
                    }
                    Preferences::from(&app.config)
                });
                state.borrow_mut().settings_window_open = false;
                report_dialog_error(state, "settings-window-failed", result);
            }
            EditTargetNote(targets) => {
                let owner = state.borrow().dialog_owner();
                let result = prompt_target_note(owner, &targets, |note| {
                    let mut app = state.borrow_mut();
                    app.runtime.live.ending() || app.save_target_note(&targets, note)
                });
                report_dialog_error(state, "target-note-window-failed", result);
            }
            ShowIssues(issues) => show_issues(state, issues),
            ShowPidHelp => {
                let owner = state.borrow().dialog_owner();
                let text = owner.language.strings();
                let _ = owner.info(text.pid_details_help_title(), text.pid_details_help());
            }
            ShowTrayMenu => {
                let menu = state.borrow().prepare_tray_menu();
                let Some(id) = menu.show() else { return };
                if state.borrow().runtime.live.ending() {
                    return;
                }
                let command = Command::from_message(WPARAM(id as usize), LPARAM(0));
                let next = state.borrow_mut().command(command);
                if let Some(next) = next {
                    next.run(hwnd, state);
                }
            }
            ShowTargetContextMenu(menu) => {
                let next = menu
                    .show()
                    .and_then(|id| menu.apply(&mut state.borrow_mut(), id));
                if let Some(request) = next {
                    EditTargetNote(request).run(hwnd, state);
                }
            }
            RefreshTheme => {
                let flags = RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW;
                let _ = win32::redraw(hwnd, None, flags);
            }
            ShowProcessResults(picker) => picker.show_pending(),
            ShowMainWindow => show_main_window(hwnd),
            HideToTray => unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            },
            Close => {
                let warning = state.borrow_mut().prepare_for_destroy();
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
                    let _ = notice.info(
                        crate::i18n::APP_TITLE,
                        notice.language.strings().issue_ignored_explanation(),
                    );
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

    pub(super) fn command(&mut self, command: Command) -> Option<Action> {
        use Action::*;
        let Command {
            id,
            notification,
            source,
        } = command;
        if self.search.is_results_window(source) {
            return None;
        }
        // 검색란에서 목록으로 포커스를 옮겨도 Ctrl이나 Shift로 기존 선택을 이어갈 수 있게 함
        if id != ID_TARGETS && !(id == ID_RUNNING && notification == EN_KILLFOCUS as u16) {
            self.target_list.clear_selection();
        }
        if !matches!(id, ID_RUNNING | ID_PROCESS_SEARCH_TOGGLE | ID_ADD_SELECTED) {
            self.search.hide_results();
        }

        match id {
            ID_SHOW => return Some(ShowMainWindow),
            ID_ADD_SELECTED => self.add_process_picker_target(),
            ID_PROCESS_SOURCE => {
                let index = self.search.scope.as_mut()?.selection_change(notification)?;
                self.set_process_list_source(if index == 0 {
                    ProcessSource::AudioSessions
                } else {
                    ProcessSource::AllProcesses
                });
            }
            ID_TOGGLE_PROCESS_DETAILS => {
                self.set_process_details(win32::is_checked(self.search.pid_toggle))
            }
            ID_PID_DETAILS_HELP => return Some(ShowPidHelp),
            ID_RUNNING if notification == EN_CHANGE as u16 => {
                self.search_running_processes(true);
            }
            ID_RUNNING if notification == EN_SETFOCUS as u16 => {
                self.refresh_processes_if_stale(super::process_search::ProcessRead::Requested);
            }
            ID_PROCESS_SEARCH_TOGGLE => self.toggle_process_results(),
            ID_SETTINGS => {
                self.settings_window_open = true;
                return Some(OpenSettings);
            }
            ID_ISSUE_DETAILS => {
                let mask = self.issues.visible_mask();
                return (mask != 0).then_some(ShowIssues(mask));
            }
            ID_STATUS | ID_PAUSE => self.toggle_pause(),
            ID_HIDE => {
                return self.prepare_hide_to_tray().then_some(HideToTray);
            }
            ID_QUIT => return Some(Close),
            ID_TARGETS if notification == LBN_DBLCLK as u16 => {
                self.reload_config(Reload::IfChanged);
                return Some(EditTargetNote(vec![self.selected_target()?.clone()]));
            }
            _ => {}
        }
        None
    }
}
