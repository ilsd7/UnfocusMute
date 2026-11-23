use super::*;
use crate::windows_app::ui::win32::to_wide;
use windows::core::{PCWSTR, w};

#[derive(Clone, Copy)]
enum SettingsLink {
    ConfigFolder,
    Github,
}

impl SettingsLink {
    fn open(self, owner: DialogOwner) {
        let strings = owner.language.strings();
        let (target, label, code) = match self {
            SettingsLink::ConfigFolder => (
                config_folder(),
                strings.open_config_failed(),
                "open-config-folder-failed",
            ),
            SettingsLink::Github => (
                Ok(to_wide(GITHUB_PAGE_URL)),
                strings.open_github_failed(),
                "open-github-page-failed",
            ),
        };
        if let Err(detail) = target.and_then(|target| open_link(owner.hwnd, &target)) {
            owner.report(&IssueDialogContent {
                title: strings.status_issue(),
                summary: label,
                explanation: None,
                detail: Some(detail.into()),
                diagnostic_code: Some(code),
                allow_ignore: false,
            });
        }
    }
}

fn config_folder() -> std::result::Result<Vec<u16>, String> {
    let file = cached_config_file_path().map_err(|error| error.to_string())?;
    let dir = file
        .parent()
        .ok_or("settings file path has no parent directory")?;
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    Ok(crate::windows_app::ui::win32::path_to_wide(dir))
}

fn open_link(parent: HWND, target: &[u16]) -> std::result::Result<(), String> {
    let result = unsafe {
        ShellExecuteW(
            Some(parent),
            w!("open"),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOW,
        )
    }
    .0 as isize;
    if result <= 32 {
        Err(format!("ShellExecuteW failed with code {result}"))
    } else {
        Ok(())
    }
}

impl SettingsWindow {
    pub(super) fn external_action(&self, hwnd: HWND, id: i32) -> DialogCommand {
        let link = match id {
            ID_SETTINGS_WINDOW_OPEN_CONFIG => SettingsLink::ConfigFolder,
            ID_SETTINGS_WINDOW_GITHUB => SettingsLink::Github,
            _ => return DialogCommand::Handled,
        };
        let owner = DialogOwner {
            hwnd,
            resources: self.resources,
            language: self.form.values.language,
            theme: self.form.values.theme,
        };
        DialogCommand::AfterBorrow(Box::new(move || link.open(owner)))
    }
}
