use super::send;
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::UI::HiDpi::{GetDpiForSystem, GetSystemMetricsForDpi};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, HICON, ICON_BIG, ICON_SMALL, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTCOLOR,
    LR_SHARED, LoadIconW, LoadImageW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, WM_SETICON,
};
use windows::core::PCWSTR;

const APP_ICON_RESOURCE_ID: u16 = 1;

#[derive(Clone, Copy, Default)]
pub(crate) struct WindowResources {
    pub(crate) instance: HINSTANCE,
    pub(crate) main_icon: HICON,
    pub(crate) small_icon: HICON,
}

impl WindowResources {
    pub(crate) unsafe fn load(instance: HINSTANCE) -> Self {
        let main_size = unsafe { GetSystemMetrics(SM_CXICON).max(GetSystemMetrics(SM_CYICON)) };
        let small_size = unsafe {
            let dpi = GetDpiForSystem();
            GetSystemMetricsForDpi(SM_CXSMICON, dpi).max(GetSystemMetricsForDpi(SM_CYSMICON, dpi))
        };
        let resource = int_resource(APP_ICON_RESOURCE_ID);
        let sized = |size| {
            unsafe {
                LoadImageW(
                    Some(instance),
                    resource,
                    IMAGE_ICON,
                    size,
                    size,
                    LR_DEFAULTCOLOR | LR_SHARED,
                )
            }
            .ok()
            .map(|handle| HICON(handle.0))
        };
        let main_icon = sized(main_size)
            .or_else(|| unsafe { LoadIconW(Some(instance), resource) }.ok())
            .or_else(|| unsafe { LoadIconW(None, IDI_APPLICATION) }.ok())
            .unwrap_or_default();
        Self {
            instance,
            main_icon,
            small_icon: sized(small_size).unwrap_or(main_icon),
        }
    }

    pub(crate) fn apply_icons(self, hwnd: HWND) {
        for (size, icon) in [(ICON_BIG, self.main_icon), (ICON_SMALL, self.small_icon)] {
            unsafe { send(hwnd, WM_SETICON, size as usize, icon.0 as isize) };
        }
    }
}

#[allow(clippy::manual_dangling_ptr)]
fn int_resource(id: u16) -> PCWSTR {
    PCWSTR(id as usize as *const u16)
}
