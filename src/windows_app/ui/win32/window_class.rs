use super::super::prelude::*;
use super::{WindowResources, with_wide_text};

pub(in super::super) struct WindowClass {
    name: PCWSTR,
    instance: HINSTANCE,
    registered: bool,
}

impl WindowClass {
    /// name이 가리키는 문자열은 클래스 해제까지 유효해야 함. 중첩 대화상자는 기존 등록을 재사용
    pub(in super::super) unsafe fn register(
        name: PCWSTR,
        proc: WNDPROC,
        resources: WindowResources,
        cursor: HCURSOR,
    ) -> Self {
        let instance = resources.instance;
        let class = WNDCLASSW {
            lpfnWndProc: proc,
            hInstance: instance,
            hIcon: resources.main_icon,
            hCursor: cursor,
            lpszClassName: name,
            ..Default::default()
        };
        Self {
            name,
            instance,
            registered: unsafe { RegisterClassW(&class) } != 0,
        }
    }

    /// 창 프로시저가 data를 참조하는 동안에는 호출자가 값을 옮기거나 해제하면 안 됨
    pub(in super::super) unsafe fn create(
        &self,
        owner: Option<HWND>,
        title: &str,
        style: WINDOW_STYLE,
        [x, y, width, height]: [i32; 4],
        data: &impl Sized,
    ) -> windows::core::Result<HWND> {
        with_wide_text(title, |title| unsafe {
            CreateWindowExW(
                Default::default(),
                self.name,
                title,
                style,
                x,
                y,
                width,
                height,
                owner,
                None,
                Some(self.instance),
                Some(std::ptr::from_ref(data).cast()),
            )
        })
    }
}

impl Drop for WindowClass {
    fn drop(&mut self) {
        if self.registered {
            let _ = unsafe { UnregisterClassW(self.name, Some(self.instance)) };
        }
    }
}
