use super::control_geometry::scaled_control_rect;
use super::{install_hover_feedback, with_wide_text};
use crate::windows_app::error::{Result, windows_error};
use std::ffi::c_void;
use windows::Win32::Foundation::{HINSTANCE, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_MULTILINE, BS_OWNERDRAW, CreateWindowExW, HMENU, WINDOW_EX_STYLE,
    WINDOW_STYLE, WS_CHILD, WS_CLIPSIBLINGS, WS_EX_CLIENTEDGE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_POPUP, WS_TABSTOP, WS_VISIBLE,
};
use windows::core::{PCWSTR, w};

#[derive(Clone, Copy)]
pub(crate) struct ControlParent {
    pub(crate) hwnd: HWND,
    pub(crate) instance: HINSTANCE,
}

// 부모가 STATIC 창이라 자식 컨트롤의 WM_COMMAND는 앱의 메시지 처리기까지 전달되지 않음
#[cfg(test)]
pub(crate) struct TestWindow {
    pub(crate) controls: ControlParent,
}

#[cfg(test)]
impl TestWindow {
    pub(crate) fn new(bounds: [i32; 4]) -> Self {
        Self::create(scaled_control_rect(bounds), WS_VISIBLE | WS_CLIPSIBLINGS)
    }

    pub(crate) fn hidden(bounds: [i32; 4]) -> Self {
        Self::create(bounds, WINDOW_STYLE(0))
    }

    fn create(bounds: [i32; 4], style: WINDOW_STYLE) -> Self {
        use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;
        let root = ControlParent {
            hwnd: HWND_MESSAGE,
            instance: HINSTANCE::default(),
        };
        let hwnd = root
            .create_child_pixels(ChildClass::Label, "", WS_CHILD | style, bounds, 0)
            .unwrap();
        Self {
            controls: ControlParent { hwnd, ..root },
        }
    }

    pub(crate) fn child(&self, class: ChildClass, style: WINDOW_STYLE, bounds: [i32; 4]) -> HWND {
        self.controls
            .create_child_pixels(class, "", WS_CHILD | style, bounds, 0)
            .unwrap()
    }
    pub(crate) fn popup(bounds: [i32; 4], owner: Option<HWND>) -> Self {
        let root = ControlParent {
            hwnd: owner.unwrap_or_default(),
            instance: HINSTANCE::default(),
        };
        let hwnd = root
            .popup(ChildClass::Label, None, WINDOW_STYLE(0), bounds)
            .unwrap();
        Self {
            controls: ControlParent { hwnd, ..root },
        }
    }
}

#[cfg(test)]
impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::DestroyWindow(self.controls.hwnd);
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum ChildClass {
    Label,
    Button,
    Edit,
    ComboBox,
    ListBox,
}

impl ControlParent {
    pub(crate) fn label(self, text: &str, style: WINDOW_STYLE, bounds: [i32; 4]) -> Result<HWND> {
        self.create(ChildClass::Label, text, style, bounds, 0)
    }

    pub(crate) fn create(
        self,
        class: ChildClass,
        text: &str,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
        id: i32,
    ) -> Result<HWND> {
        self.create_child_pixels(
            class,
            text,
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | style,
            scaled_control_rect(bounds),
            id,
        )
    }

    fn create_child_pixels(
        self,
        class: ChildClass,
        text: &str,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
        id: i32,
    ) -> Result<HWND> {
        let extended = match class {
            ChildClass::ComboBox => WS_EX_CLIENTEDGE,
            _ => WINDOW_EX_STYLE(0),
        };
        self.create_pixels(class, Some(text), style, extended, bounds, Some(id))
            .map_err(|error| {
                windows_error(format_args!("CreateWindowExW (control {id})"), error).into()
            })
    }

    pub(crate) fn popup(
        self,
        class: ChildClass,
        title: Option<&str>,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
    ) -> windows::core::Result<HWND> {
        self.create_pixels(
            class,
            title,
            WS_POPUP | style,
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            bounds,
            None,
        )
    }

    fn create_pixels(
        self,
        class: ChildClass,
        text: Option<&str>,
        style: WINDOW_STYLE,
        extended: WINDOW_EX_STYLE,
        [x, y, width, height]: [i32; 4],
        id: Option<i32>,
    ) -> windows::core::Result<HWND> {
        let class_name = match class {
            ChildClass::Label => w!("STATIC"),
            ChildClass::Button => w!("BUTTON"),
            ChildClass::Edit => w!("EDIT"),
            ChildClass::ComboBox => w!("COMBOBOX"),
            ChildClass::ListBox => w!("LISTBOX"),
        };
        let create = |title| unsafe {
            CreateWindowExW(
                extended,
                class_name,
                title,
                style,
                x,
                y,
                width,
                height,
                Some(self.hwnd),
                id.map(|id| HMENU(id as isize as *mut c_void)),
                Some(self.instance),
                None,
            )
        };
        match text {
            Some("") => create(w!("")),
            Some(text) => with_wide_text(text, create),
            None => create(PCWSTR::null()),
        }
    }

    pub(crate) fn button(self, id: i32, text: &str, bounds: [i32; 4]) -> Result<HWND> {
        let button = self.create(
            ChildClass::Button,
            text,
            WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            bounds,
            id,
        )?;
        unsafe { install_hover_feedback(button, button) };
        Ok(button)
    }

    pub(crate) fn checkbox(self, id: i32, text: &str, bounds: [i32; 4]) -> Result<HWND> {
        self.create(
            ChildClass::Button,
            text,
            WS_TABSTOP | WINDOW_STYLE((BS_AUTOCHECKBOX | BS_MULTILINE) as u32),
            bounds,
            id,
        )
    }
}
