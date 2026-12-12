mod audio;
mod com;
pub(crate) mod error;
mod process;
mod startup;
mod ui;
use crate::wide;
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;

pub(crate) use ui::{run, show_startup_error};

pub(super) fn module_instance() -> windows::core::Result<HINSTANCE> {
    unsafe { GetModuleHandleW(None) }.map(Into::into)
}

fn error_message_box(owner: Option<HWND>, title: &str, body: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    use windows::core::PCWSTR;

    let body = wide::to_wide(body);
    let title = wide::to_wide(title);
    unsafe {
        let _ = MessageBoxW(
            owner,
            PCWSTR(body.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}
