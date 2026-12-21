use super::super::prelude::*;
use super::super::{
    AppWindow,
    choice_combo::{self, ChoiceCombo, ChoiceComboIds},
    search_picker::SearchPicker,
    targets::TargetList,
    theme::apply_native_control_theme,
    window_proc::WindowState,
};
use super::{EMPTY_TITLE_BOUNDS, position_target_list};

#[derive(Default)]
pub(in super::super) struct HeaderControls {
    pub(in super::super) status: HWND,
    pub(in super::super) issue_message: HWND,
    pub(in super::super) settings_button: HWND,
}

impl AppWindow {
    pub(in super::super) unsafe fn create_controls(&mut self) -> Result<()> {
        let controls = ControlParent {
            hwnd: self.hwnd,
            instance: self.resources.instance,
        };

        self.header.status = controls.button(ID_STATUS, "", [0; 4])?;
        self.header.issue_message = controls.button(ID_ISSUE_DETAILS, "", [0; 4])?;
        self.header.settings_button = controls.button(ID_SETTINGS, "", [0; 4])?;
        let row = self.search_toolbar();
        self.search.picker = Some(SearchPicker::create(controls, &self.fonts, row.search)?);
        self.search.register_button = controls.button(ID_ADD_SELECTED, "", row.add)?;
        let scope = ChoiceComboIds {
            frame: ID_SCOPE_FRAME,
            combo: ID_PROCESS_SOURCE,
        };
        self.search.scope = Some(ChoiceCombo::create(
            controls,
            self.fonts.body.handle(),
            scope,
            row.scope,
            choice_combo::Surface::Toolbar,
            self.strings.process_sources(),
            0,
        )?);
        self.search.pid_toggle =
            controls.checkbox(ID_TOGGLE_PROCESS_DETAILS, PID_LABEL, row.pid)?;
        apply_native_control_theme(self.search.pid_toggle);
        self.search.pid_help = controls.button(
            ID_PID_DETAILS_HELP,
            self.strings.pid_details_help_title(),
            row.help,
        )?;
        win32::show_control(self.search.pid_help, false);

        self.search.update_register_button();

        // WS_CLIPSIBLINGS로 목록에 가려지지 않도록 빈 목록 안내를 먼저 생성
        self.target_list.empty_title = controls.label(
            "",
            SS_CENTER_STYLE | SS_CENTERIMAGE_STYLE | SS_ENDELLIPSIS_STYLE,
            EMPTY_TITLE_BOUNDS,
        )?;
        self.target_list.hwnd =
            unsafe { controls.target_list(win32::window_data(self.hwnd).cast(), [0; 4])? };
        position_target_list(self.target_list.hwnd);
        self.target_list
            .view
            .scrollbar
            .attach(controls, self.target_list.hwnd)?;
        apply_native_control_theme(self.target_list.hwnd);
        self.apply_font_to_controls(self.fonts.body.handle(), true);
        Ok(())
    }
}

impl ControlParent {
    // state는 자식 목록이 파괴될 때까지 유효해야 함
    pub(in super::super) unsafe fn target_list(
        self,
        state: *const WindowState,
        bounds: [i32; 4],
    ) -> Result<HWND> {
        let flags = LBS_EXTENDEDSEL
            | LBS_NOTIFY
            | LBS_OWNERDRAWVARIABLE
            | LBS_HASSTRINGS
            | LBS_NOINTEGRALHEIGHT;
        let style = WS_TABSTOP | WS_VSCROLL | WINDOW_STYLE(flags as u32);
        let list = self.create(win32::LIST, "", style, bounds, ID_TARGETS)?;
        unsafe { TargetList::attach_subclass(list, 1, state as usize) }
            .context("install target list handler")?;
        Ok(list)
    }
}
