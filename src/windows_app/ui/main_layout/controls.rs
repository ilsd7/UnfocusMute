use super::super::{
    AppWindow,
    choice_combo::{self, ChoiceCombo, ChoiceComboIds},
    constants::*,
    search_picker::SearchPicker,
    targets::target_list_subclass_proc,
    theme::apply_native_control_theme,
    win32::{self, ChildClass, ControlParent, set_flat_button_full_height},
    window_proc::WindowState,
};
use super::{EMPTY_TITLE_BOUNDS, position_target_list};
use crate::windows_app::error::Result;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    LBS_EXTENDEDSEL, LBS_HASSTRINGS, LBS_NOINTEGRALHEIGHT, LBS_NOTIFY, LBS_OWNERDRAWVARIABLE,
    WINDOW_STYLE, WS_TABSTOP, WS_VSCROLL,
};

impl AppWindow {
    pub(in crate::windows_app::ui) unsafe fn create_controls(&mut self) -> Result<()> {
        let controls = ControlParent {
            hwnd: self.hwnd,
            instance: self.resources.instance,
        };

        self.controls.status = controls.button(ID_STATUS, "", [0; 4])?;
        self.controls.issue_message = controls.button(ID_ISSUE_DETAILS, "", [0; 4])?;
        self.controls.settings_button = controls.button(ID_SETTINGS, "", [0; 4])?;
        let row = self.search_toolbar();
        self.search.picker =
            Some(unsafe { SearchPicker::create(controls, &self.fonts, row.search)? });
        let scope = ChoiceComboIds {
            frame: ID_SCOPE_FRAME,
            combo: ID_PROCESS_SOURCE,
        };
        self.search.scope = Some(unsafe {
            ChoiceCombo::create(
                controls,
                self.fonts.body.handle(),
                scope,
                row.scope,
                choice_combo::Surface::Toolbar,
                &self.strings.process_sources(),
                0,
            )?
        });
        self.controls.pid_toggle = controls.checkbox(ID_TOGGLE_PROCESS_DETAILS, "PID", row.pid)?;
        apply_native_control_theme(self.controls.pid_toggle);
        self.controls.pid_help = controls.button(
            ID_PID_DETAILS_HELP,
            self.strings.pid_details_help_title(),
            row.help,
        )?;
        win32::show_control(self.controls.pid_help, false);
        self.controls.add_selected_button = controls.button(ID_ADD_SELECTED, "", row.add)?;

        self.controls.target_list =
            unsafe { controls.target_list(win32::window_data(self.hwnd).cast(), [0; 4])? };
        position_target_list(self.controls.target_list);
        apply_native_control_theme(self.controls.target_list);
        self.controls.target_empty_title = controls.label(
            "",
            SS_CENTER_STYLE | SS_CENTERIMAGE_STYLE | SS_ENDELLIPSIS_STYLE,
            EMPTY_TITLE_BOUNDS,
        )?;
        let _ = set_flat_button_full_height(self.controls.add_selected_button);
        self.apply_font_to_controls(self.fonts.body.handle(), true);
        Ok(())
    }
}

impl ControlParent {
    // state는 자식 목록이 파괴될 때까지 유효해야 함
    pub(in crate::windows_app::ui) unsafe fn target_list(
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
        let list = self.create(ChildClass::ListBox, "", style, bounds, ID_TARGETS)?;
        unsafe {
            win32::attach_subclass(
                list,
                Some(target_list_subclass_proc),
                1,
                state as usize,
                "install target list handler",
            )?;
        }
        Ok(list)
    }
}
