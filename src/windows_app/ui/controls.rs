use windows::Win32::Foundation::HWND;

#[derive(Clone, Copy, Default)]
pub(super) struct Controls {
    pub(super) status: HWND,
    pub(super) issue_message: HWND,
    pub(super) target_list: HWND,
    pub(super) target_empty_title: HWND,
    pub(super) pid_toggle: HWND,
    pub(super) pid_help: HWND,
    pub(super) add_selected_button: HWND,
    pub(super) settings_button: HWND,
}

impl Controls {
    pub(super) fn all(self) -> [HWND; 8] {
        [
            self.status,
            self.issue_message,
            self.target_list,
            self.target_empty_title,
            self.pid_toggle,
            self.pid_help,
            self.add_selected_button,
            self.settings_button,
        ]
    }
}
