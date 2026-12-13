mod keyboard;
mod registration;
use super::AppWindow;
use super::choice_combo::ChoiceCombo;
use super::prelude::*;
use super::process_choice::{ProcessChoice, ProcessRows, numeric_pid_input};
use super::search_picker::{SearchFieldPart, SearchPicker};
use super::status::StatusIssue;
use super::win32::window_text_into;
use crate::i18n::Strings;
use crate::windows_app::process::{ListCoverage, ProcessList, collect_process_snapshot};
use registration::RegistrationRequest;
use std::{rc::Rc, time::Instant};

#[derive(Clone, Copy, Eq, PartialEq)]
enum SearchUpdate {
    Query { rebuild: bool },
    RefreshChoices,
    ChangeMode,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ProcessRead {
    Prefetch,
    Requested,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ProcessSource {
    #[default]
    AudioSessions,
    AllProcesses,
}

#[derive(Default)]
pub(super) struct ProcessSearch {
    pub(super) pid_toggle: HWND,
    pub(super) pid_help: HWND,
    pub(super) register_button: HWND,
    pub(super) picker: Option<Rc<SearchPicker>>,
    pub(super) scope: Option<ChoiceCombo>,
    list: ProcessList,
    rows: ProcessRows,
    query: String,
    register_enabled: Option<bool>,
    request: RegistrationRequest,
    last_refresh: Option<Instant>,
    pub(super) source: ProcessSource,
    pub(super) by_pid: bool,
}
impl ProcessSearch {
    fn closed_picker(&self) -> Option<&SearchPicker> {
        self.picker.as_deref().filter(|p| !p.open_or_pending())
    }

    // 후보를 고르는 도중에는 오디오 변경 알림이 와도 목록 순서를 유지
    fn refresh_on_audio_change(&self, focus: HWND) -> bool {
        self.source == ProcessSource::AudioSessions
            && self.query.is_empty()
            && self.request.is_typed()
            && self.closed_picker().is_some_and(|p| p.edit() == focus)
    }

    pub(super) fn invalidate_audio_sessions(&mut self) {
        if self.source == ProcessSource::AudioSessions {
            self.last_refresh = None;
        }
    }

    fn retry_due(&self) -> bool {
        self.source == ProcessSource::AudioSessions
            && self.list.coverage == ListCoverage::Failed
            && self.refresh_due()
    }

    fn refresh_due(&self) -> bool {
        self.last_refresh
            .is_none_or(|last| last.elapsed() >= PROCESS_REFRESH_STALE_INTERVAL)
    }

    fn rebuild_choices(&mut self, strings: &Strings) -> ProcessRows {
        let next =
            ProcessRows::from_processes(&self.list.rows, self.by_pid, strings.process_count());
        std::mem::replace(&mut self.rows, next)
    }

    fn is_unfiltered(&self) -> bool {
        self.query.is_empty() && self.rows.len() == self.rows.total()
    }

    fn show_matches(&mut self, update: SearchUpdate, strings: &Strings, sync_edit: bool) {
        match update {
            SearchUpdate::ChangeMode => {
                // PID 모드로 바꿔도 선택한 파일명은 유지. 앱이 종료됐다고 비슷한 이름의 다른 앱을 고르면 안 됨
                self.request = self
                    .selected_name()
                    .map_or(RegistrationRequest::Input, |name| {
                        RegistrationRequest::Filename(name.to_owned())
                    });
                if let RegistrationRequest::Filename(name) = &self.request {
                    self.query.clone_from(name);
                }
            }
            SearchUpdate::Query { .. } => self.request = RegistrationRequest::Input,
            SearchUpdate::RefreshChoices => {}
        }
        let exact = self.by_pid && self.selected_name() == Some(self.query.as_str());
        let previous = (!matches!(update, SearchUpdate::Query { rebuild: false }))
            .then(|| self.rebuild_choices(strings));
        let filtered = self.rows.filter(&self.query, exact);
        let changed = previous
            .as_ref()
            .map_or(filtered, |old| self.rows.changed_from(old));
        let preserved = previous
            .as_ref()
            .filter(|_| update == SearchUpdate::RefreshChoices);
        if preserved.is_some() && changed.is_none() {
            return self.update_register_button();
        }
        if let Some(choice) = preserved.and_then(|old| self.request.choice(old)) {
            self.request = match self.rows.visible_index(choice) {
                Some(row) => RegistrationRequest::Chosen(row),
                None if choice.pid.is_some() => RegistrationRequest::MissingPid(choice.name.into()),
                None => RegistrationRequest::Filename(choice.name.into()),
            };
        }
        let text = self.request.field_text(&self.rows, &self.query);
        let allow_completion =
            self.request.is_typed() && !(self.by_pid && numeric_pid_input(text).is_some());
        if let Some(picker) = &self.picker {
            if preserved.is_none() {
                picker.resume_completion();
            }
            picker.show_matches(
                text,
                allow_completion,
                &self.rows,
                changed,
                preserved,
                sync_edit,
            );
        }
        self.update_register_button();
    }

    fn clear(&mut self, strings: &Strings) {
        self.query.clear();
        self.show_matches(SearchUpdate::Query { rebuild: false }, strings, true);
    }

    pub(super) fn is_results_window(&self, hwnd: HWND) -> bool {
        self.picker
            .as_ref()
            .is_some_and(|picker| picker.is_results_window(hwnd))
    }

    fn show_results(&self) {
        if let Some(picker) = &self.picker {
            picker.focus_edit();
            picker.request_open();
        }
    }

    pub(super) fn hide_results(&self) {
        if let Some(picker) = &self.picker {
            picker.hide_popup(self.request.row());
        }
    }

    pub(super) fn dismiss_results(&self) -> bool {
        if let Some(picker) = &self.picker
            && picker.open_or_pending()
        {
            picker.dismiss_to_edit(self.request.row());
            return true;
        }
        false
    }

    fn update_placeholder(&self, strings: &'static Strings) {
        if let Some(picker) = &self.picker {
            let cue = if self.by_pid {
                strings.pid_search_placeholder()
            } else {
                strings.process_search_placeholder()
            };
            let empty_hint = (self.source == ProcessSource::AudioSessions
                && self.list.coverage == ListCoverage::Complete
                && self.list.rows.is_empty())
            .then(|| strings.no_audio_apps());
            picker.set_placeholder(cue, empty_hint);
        }
    }

    pub(super) fn choose_result(&mut self, result_index: usize) {
        if let Some(choice) = self.rows.at(result_index) {
            self.request = RegistrationRequest::Chosen(result_index);
            if let Some(picker) = &self.picker {
                picker.commit_text(result_index, choice.edit_text());
            }
        }
        self.update_register_button();
    }
}

impl AppWindow {
    pub(super) fn retry_audio_search(&mut self) {
        if self.search.retry_due() {
            self.refresh_focused_audio_search();
        }
    }

    pub(super) fn refresh_focused_audio_search(&mut self) {
        if self.search.refresh_on_audio_change(unsafe { GetFocus() }) {
            self.refresh_processes(ProcessRead::Prefetch);
        }
    }

    fn read_processes(&mut self, read: ProcessRead) -> bool {
        let (changed, error) = self.search.list.refresh(|rows| match self.search.source {
            ProcessSource::AudioSessions => {
                super::audio_runtime::refresh_audio_controller(&mut self.runtime.audio, self.hwnd)?
                    .session_processes(rows)
            }
            ProcessSource::AllProcesses => collect_process_snapshot(rows),
        });
        self.finish_process_read(read, error);
        changed
    }

    fn finish_process_read(&mut self, read: ProcessRead, error: Option<AppError>) {
        self.search.last_refresh = Some(Instant::now());
        if error.is_none()
            || read == ProcessRead::Requested
            || (self.search.source == ProcessSource::AudioSessions && self.monitoring_needs_audio())
        {
            self.report_issue(StatusIssue::ProcessListUnavailable, error);
        }
        self.search.update_placeholder(self.strings);
    }

    fn refresh_processes(&mut self, read: ProcessRead) {
        if self.read_processes(read) {
            self.search
                .show_matches(SearchUpdate::RefreshChoices, self.strings, true);
        } else if read == ProcessRead::Requested {
            self.search.update_register_button();
        }
    }

    pub(super) fn refresh_processes_if_stale(&mut self, read: ProcessRead) {
        if self.search.refresh_due()
            || (read == ProcessRead::Requested
                && self.search.list.coverage != ListCoverage::Complete)
        {
            self.refresh_processes(read);
        }
    }

    pub(super) fn update_search_visibility(&mut self, visible: bool) {
        if visible {
            self.refresh_processes_if_stale(ProcessRead::Prefetch);
        } else {
            self.search.hide_results();
            self.release_idle_audio();
        }
    }

    pub(super) fn search_running_processes(&mut self, show_results: bool) {
        let Some(picker) = &self.search.picker else {
            return;
        };
        if !window_text_into(picker.edit(), &mut self.search.query)
            && self.search.request.is_typed()
        {
            self.search.update_register_button();
            return;
        }
        let rebuild = self.search.refresh_due() && self.read_processes(ProcessRead::Requested);
        self.search
            .show_matches(SearchUpdate::Query { rebuild }, self.strings, false);
        if show_results && !self.search.rows.is_empty() {
            self.search.show_results();
        }
    }

    fn open_process_results(&mut self) {
        self.prepare_running_process_picker();
        self.search.show_results();
    }

    pub(super) fn click_search_frame(&mut self, point: POINT) -> bool {
        let Some(picker) = &self.search.picker else {
            return false;
        };
        match picker.frame_part_at(point) {
            Some(SearchFieldPart::Edit) => {
                picker.click_edit_padding();
                self.open_process_results();
            }
            Some(SearchFieldPart::Toggle) => self.toggle_process_results(),
            None => return false,
        }
        true
    }

    fn prepare_running_process_picker(&mut self) {
        if self.search.closed_picker().is_none() {
            return;
        }
        self.refresh_processes_if_stale(ProcessRead::Requested);
        if self.search.input_text().trim().is_empty() && !self.search.is_unfiltered() {
            self.search.clear(self.strings);
        }
    }

    pub(super) fn toggle_process_results(&mut self) {
        let Some(picker) = &self.search.picker else {
            return;
        };
        if picker.open_or_pending() {
            picker.focus_edit();
            picker.hide_popup(self.search.request.row());
        } else {
            self.open_process_results();
        }
    }

    pub(super) fn set_process_list_source(&mut self, source: ProcessSource) {
        if self.search.source == source {
            return;
        }
        self.search.source = source;
        if source == ProcessSource::AllProcesses {
            self.release_idle_audio();
        }
        if matches!(self.search.request, RegistrationRequest::InferredName(_)) {
            self.search.request = RegistrationRequest::Input;
        }
        self.layout_search_toolbar();
        self.redraw_search_toolbar();
        self.refresh_processes(ProcessRead::Requested);
    }

    pub(super) fn localize_process_search(&mut self) {
        self.search.update_placeholder(self.strings);
        if !self.search.by_pid && self.search.rows.total() != 0 {
            self.search
                .show_matches(SearchUpdate::RefreshChoices, self.strings, true);
        }
    }

    pub(super) fn set_process_details(&mut self, enabled: bool) {
        if self.search.by_pid == enabled {
            return;
        }
        let choose_pid = enabled && !self.search.request.is_typed();
        self.search.by_pid = enabled;
        self.search.update_placeholder(self.strings);
        self.layout_search_toolbar();
        win32::show_control(self.search.pid_help, self.search.by_pid);
        self.redraw_search_toolbar();
        if choose_pid || self.search.refresh_due() {
            self.read_processes(ProcessRead::Requested);
        }
        self.search
            .show_matches(SearchUpdate::ChangeMode, self.strings, true);
        if choose_pid
            && !self.search.rows.is_empty()
            && (self.search.list.coverage == ListCoverage::Partial || self.search.rows.len() > 1)
        {
            self.search.show_results();
        }
    }
}

#[cfg(test)]
mod tests;
