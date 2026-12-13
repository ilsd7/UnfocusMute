use super::super::Reload;
use super::super::{process_choice::PidQuery, win32::enable_control};
use super::{
    AppWindow, ListCoverage, ProcessChoice, ProcessRead, ProcessRows, ProcessSearch,
    window_text_into,
};
use crate::config::{is_supported_normalized_target_process_name, normalize_manual_process_name};
use std::borrow::Cow;
use std::rc::Rc;
use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;

#[derive(Default)]
pub(super) enum RegistrationRequest {
    #[default]
    Input,
    InferredName(String),
    Chosen(usize),
    Filename(String),
    // 선택한 PID가 사라지면 파일명 모드로 돌아갈 때 쓸 이름만 보관
    MissingPid(String),
}

impl RegistrationRequest {
    pub(super) fn row(&self) -> Option<usize> {
        match self {
            Self::Chosen(row) => Some(*row),
            _ => None,
        }
    }

    pub(super) fn choice<'a>(&self, rows: &'a ProcessRows) -> Option<ProcessChoice<'a>> {
        rows.at(self.row()?)
    }

    pub(super) fn is_typed(&self) -> bool {
        matches!(self, Self::Input | Self::InferredName(_))
    }

    pub(super) fn field_text<'a>(&'a self, rows: &'a ProcessRows, query: &'a str) -> &'a str {
        match self {
            Self::Filename(name) => name,
            _ => self.choice(rows).map_or(query, ProcessChoice::edit_text),
        }
    }
}

impl ProcessSearch {
    pub(super) fn selected_name(&self) -> Option<&str> {
        match &self.request {
            RegistrationRequest::Filename(name) | RegistrationRequest::MissingPid(name) => {
                Some(name)
            }
            request => request.choice(&self.rows).map(|choice| choice.name),
        }
    }

    pub(super) fn input_text(&self) -> &str {
        if self.by_pid && self.request.row().is_some() {
            &self.query
        } else {
            self.request.field_text(&self.rows, &self.query)
        }
    }

    pub(super) fn read_input<'a>(&self, scratch: &'a mut String) -> Option<&'a str> {
        let picker = self.picker.as_ref()?;
        if !self.request.is_typed() {
            return Some("");
        }
        // EN_CHANGE가 도착하기 전에 등록을 누를 수 있음
        window_text_into(picker.edit(), scratch);
        Some(scratch)
    }

    pub(super) fn remember_pid_candidate(&mut self, text: &str) {
        if matches!(self.request, RegistrationRequest::Input)
            && let Some((name, _)) = self.target(text)
        {
            self.request = RegistrationRequest::InferredName(name.into_owned());
        }
    }

    pub(super) fn refreshed_pid_target<'a>(
        &'a self,
        text: &'a str,
    ) -> Option<(Cow<'a, str>, Option<u32>)> {
        // 파일명으로 PID를 고를 때만 전체 목록이 필요함. 일부만 보면 같은 이름의 다른 PID를 놓칠 수 있음
        match (&self.request, self.list.coverage) {
            (RegistrationRequest::Input, _) => None,
            (_, ListCoverage::Complete)
            | (RegistrationRequest::Chosen(_), ListCoverage::Partial) => self.target(text),
            (RegistrationRequest::InferredName(_), ListCoverage::Partial) => {
                self.target_from_choice(self.pid_choice(text)?)
            }
            _ => None,
        }
    }

    pub(super) fn target<'a>(&'a self, text: &'a str) -> Option<(Cow<'a, str>, Option<u32>)> {
        let filename = match &self.request {
            RegistrationRequest::Chosen(row) => {
                return self.target_from_choice(self.rows.at(*row)?);
            }
            RegistrationRequest::MissingPid(_) => return None,
            RegistrationRequest::Filename(name) => Cow::Borrowed(name.as_str()),
            _ if text.contains('.') => normalize_manual_process_name(text)
                .filter(|name| is_supported_normalized_target_process_name(name))?,
            _ if self.by_pid => {
                return self.target_from_choice(self.pid_choice(text)?);
            }
            _ => return None,
        };
        if !self.by_pid {
            return Some((filename, None));
        }
        let range = self.rows.name_range(&filename);
        if range.len() != 1 {
            return None;
        }
        self.target_from_choice(self.rows.choice(range.start))
    }

    fn target_from_choice<'a>(
        &self,
        choice: ProcessChoice<'a>,
    ) -> Option<(Cow<'a, str>, Option<u32>)> {
        let (name, pid) = choice.identity();
        (!matches!(&self.request, RegistrationRequest::InferredName(requested) if requested != name))
            .then_some((Cow::Borrowed(name), pid))
    }

    fn pid_choice(&self, text: &str) -> Option<ProcessChoice<'_>> {
        let pid = PidQuery::parse(text)?.value?;
        self.rows.matching().find(|choice| choice.pid == Some(pid))
    }
}

impl AppWindow {
    pub(in crate::windows_app::ui) fn add_process_picker_target(&mut self) {
        let Some(text) = self.search.read_input(&mut self.display_text_buffer) else {
            return;
        };
        let target = if self.search.by_pid {
            self.search.remember_pid_candidate(text);
            self.refresh_processes(ProcessRead::Requested);
            self.search
                .read_input(&mut self.display_text_buffer)
                .and_then(|text| self.search.refreshed_pid_target(text))
        } else {
            self.search.target(text)
        };
        let Some((name, pid)) = target else {
            if self.search.by_pid && !self.search.rows.is_empty() {
                self.show_process_results();
            }
            return;
        };
        let name = Rc::<str>::from(name.as_ref());
        self.reload_config(Reload::IfChanged);
        self.register_or_select(name, pid);
    }

    fn register_or_select(&mut self, name: Rc<str>, pid: Option<u32>) {
        let identity = (name.as_ref(), pid);
        let added = !self.config.contains_normalized_target(identity)
            && self.save_config_edit(|config| config.add_normalized_target(name.clone(), pid));
        if !added && !self.config.contains_normalized_target(identity) {
            return;
        }
        self.hide_process_results();
        self.clear_process_search();
        if added {
            self.refresh_targets();
            self.tick();
            if let Some(picker) = &self.search.picker {
                picker.focus_edit();
            }
        }
        self.select_target_by_identity(identity);
        if !added && unsafe { IsWindowVisible(self.controls.target_list) }.as_bool() {
            super::win32::focus(self.controls.target_list);
        }
    }

    pub(in crate::windows_app::ui) fn update_register_button(&mut self) {
        let enabled = self.can_register_input();
        if self.register_button_enabled != Some(enabled) {
            enable_control(self.controls.add_selected_button, enabled);
            self.register_button_enabled = Some(enabled);
        }
    }

    pub(super) fn can_register_input(&self) -> bool {
        let search = &self.search;
        search.picker.is_some() && search.target(&search.query).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{Cow, ProcessSearch};
    use crate::windows_app::process::ProcessInfo;

    #[test]
    fn registering_an_existing_app_clears_input_and_reveals_its_row() {
        use super::super::super::{geometry::point, targets, targets::tests::TestList};
        use super::super::{SearchPicker, win32};
        use crate::config::AppConfig;
        use windows::Win32::UI::WindowsAndMessaging::WINDOW_STYLE;

        let mut config = AppConfig::default();
        for i in 0..24 {
            config.add_target(format!("game{i:02}.exe"));
            if i % 5 < 2 {
                config.set_target_note_at(i, "note");
            }
        }
        let (parent, picker) = SearchPicker::message_only();
        let fixture = TestList::new(parent, config, [180, 137]);
        let list = fixture.list;
        let app = &mut *fixture.state.app.borrow_mut();
        app.controls.add_selected_button =
            fixture
                .window
                .child(win32::ChildClass::Button, WINDOW_STYLE(0), [0; 4]);
        let edit = picker.edit();
        app.search.picker = Some(picker);
        let height = win32::client_rect(list).unwrap().bottom;
        for start in 0..24 {
            for row in 0..24 {
                if row % 3 == 0 {
                    targets::set_top_row(list, start);
                }
                let before = win32::list_item_rect(list, row).unwrap();
                app.search.query = format!("game{row:02}.exe");
                win32::set_text(edit, &app.search.query);
                assert!(app.can_register_input());
                app.register_or_select(app.search.query.as_str().into(), None);
                app.search.picker.as_ref().unwrap().assert_edit_text("");
                assert!(targets::selection::selected(list, row));
                let after = win32::list_item_rect(list, row).unwrap();
                if before.top < 0 {
                    assert_eq!(after.top, 0, "start={start}, row={row}");
                } else if before.bottom > height {
                    assert_eq!(after.bottom, height, "start={start}, row={row}");
                } else {
                    assert_eq!(after, before, "start={start}, row={row}");
                }
                for y in [after.top - 1, after.top, after.bottom - 1, after.bottom] {
                    if (0..height).contains(&y) {
                        let (hit, _) =
                            targets::target_list_row_at_client_point(list, point(4, y)).unwrap();
                        assert_eq!(hit == row, (after.top..after.bottom).contains(&y));
                    }
                }
            }
        }
        assert_eq!(app.config.targets.len(), 24);
        app.select_target_by_identity(("game00.exe", Some(42)));
        assert!(app.selected_target().is_none());
    }

    #[test]
    fn direct_registration_normalizes_only_valid_file_names() {
        let search = ProcessSearch::default();
        for (text, name) in [
            ("  Game.EXE  ", "game.exe"),
            (r#""Game.EXE""#, "game.exe"),
            ("\u{a0}\"Game.EXE\"\u{a0}", "game.exe"),
            ("Game.EXE\u{a0}", "game.exe"),
            ("My Game.BIN", "my game.bin"),
            ("\"\u{3000}Game.EXE\"", "\u{3000}game.exe"),
        ] {
            assert_eq!(search.target(text), Some((Cow::Borrowed(name), None)));
        }
        for text in [r"C:\Games\game.exe", "game.bin --play", "con.exe"] {
            assert_eq!(search.target(text), None, "{text}");
        }
    }

    #[test]
    fn a_single_result_never_substitutes_for_unfinished_input() {
        for by_pid in [false, true] {
            let mut search = ProcessSearch {
                by_pid,
                ..Default::default()
            };
            search.list.rows.push(ProcessInfo {
                name: "game.exe".into(),
                pid: 101,
            });
            search.rebuild_choices(crate::i18n::Language::En.strings());
            search.rows.filter("", false);
            for text in ["game", "", r#"" ""#, "\"\u{3000}\""] {
                assert_eq!(search.target(text), None);
            }
        }
    }
}
