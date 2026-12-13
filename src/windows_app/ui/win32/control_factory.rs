use super::super::prelude::*;
use super::control_geometry::scaled_control_rect;
use super::{set_hover_feedback, with_wide_text};
use crate::windows_app::error::windows_error;
use windows::Win32::UI::Controls::{WC_BUTTONW, WC_COMBOBOXW, WC_EDITW, WC_LISTBOXW, WC_STATICW};

#[derive(Clone, Copy)]
pub(in super::super) struct ControlParent {
    pub(in super::super) hwnd: HWND,
    pub(in super::super) instance: HINSTANCE,
}

// 부모가 STATIC 창이라 자식 컨트롤의 WM_COMMAND는 앱의 메시지 처리기까지 전달되지 않음
#[cfg(test)]
pub(in super::super) struct TestWindow {
    pub(in super::super) controls: ControlParent,
}

#[cfg(test)]
impl TestWindow {
    pub(in super::super) fn new(bounds: [i32; 4]) -> Self {
        Self::create(scaled_control_rect(bounds), WS_VISIBLE | WS_CLIPSIBLINGS)
    }

    pub(in super::super) fn hidden(bounds: [i32; 4]) -> Self {
        Self::create(bounds, WINDOW_STYLE(0))
    }

    fn create(bounds: [i32; 4], style: WINDOW_STYLE) -> Self {
        let root = ControlParent {
            hwnd: HWND_MESSAGE,
            instance: HINSTANCE::default(),
        };
        let hwnd = root
            .create_pixels(LABEL, Some(""), WS_CHILD | style, bounds, Some(0))
            .unwrap();
        Self {
            controls: ControlParent { hwnd, ..root },
        }
    }

    pub(in super::super) fn child(
        &self,
        class: ChildClass,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
    ) -> HWND {
        self.controls
            .create_pixels(class, Some(""), WS_CHILD | style, bounds, Some(0))
            .unwrap()
    }
    pub(in super::super) fn popup(bounds: [i32; 4], owner: Option<HWND>) -> Self {
        let root = ControlParent {
            hwnd: owner.unwrap_or_default(),
            instance: HINSTANCE::default(),
        };
        let hwnd = root.popup(LABEL, None, WINDOW_STYLE(0), bounds).unwrap();
        Self {
            controls: ControlParent { hwnd, ..root },
        }
    }
}

#[cfg(test)]
impl Drop for TestWindow {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.controls.hwnd);
        }
    }
}

#[derive(Clone, Copy)]
pub(in super::super) struct ChildClass(PCWSTR, WINDOW_EX_STYLE);

pub(in super::super) const LABEL: ChildClass = ChildClass(WC_STATICW, WINDOW_EX_STYLE(0));
pub(in super::super) const EDIT: ChildClass = ChildClass(WC_EDITW, WINDOW_EX_STYLE(0));
pub(in super::super) const BUTTON: ChildClass = ChildClass(WC_BUTTONW, WINDOW_EX_STYLE(0));
pub(in super::super) const COMBO: ChildClass = ChildClass(WC_COMBOBOXW, WS_EX_CLIENTEDGE);
pub(in super::super) const LIST: ChildClass = ChildClass(WC_LISTBOXW, WINDOW_EX_STYLE(0));

impl ControlParent {
    pub(in super::super) fn label(
        self,
        text: &str,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
    ) -> Result<HWND> {
        self.create(LABEL, text, style, bounds, 0)
    }

    pub(in super::super) fn create(
        self,
        class: ChildClass,
        text: &str,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
        id: i32,
    ) -> Result<HWND> {
        self.create_pixels(
            class,
            Some(text),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS | style,
            scaled_control_rect(bounds),
            Some(id),
        )
        .map_err(|error| {
            windows_error(format_args!("CreateWindowExW (control {id})"), error).into()
        })
    }

    pub(in super::super) fn popup(
        self,
        class: ChildClass,
        title: Option<&str>,
        style: WINDOW_STYLE,
        bounds: [i32; 4],
    ) -> windows::core::Result<HWND> {
        self.create_pixels(class, title, WS_POPUP | style, bounds, None)
    }

    fn create_pixels(
        self,
        ChildClass(name, ex_style): ChildClass,
        text: Option<&str>,
        style: WINDOW_STYLE,
        [x, y, width, height]: [i32; 4],
        id: Option<i32>,
    ) -> windows::core::Result<HWND> {
        let extended = if style.contains(WS_POPUP) {
            WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW
        } else {
            ex_style
        };
        let create = |title| unsafe {
            CreateWindowExW(
                extended,
                name,
                title,
                style,
                x,
                y,
                width,
                height,
                Some(self.hwnd),
                id.map(|id| HMENU(id as isize as _)),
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

    pub(in super::super) fn button(self, id: i32, text: &str, bounds: [i32; 4]) -> Result<HWND> {
        let button = self.create(
            BUTTON,
            text,
            WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            bounds,
            id,
        )?;
        set_hover_feedback(button, button, false);
        Ok(button)
    }

    pub(in super::super) fn checkbox(self, id: i32, text: &str, bounds: [i32; 4]) -> Result<HWND> {
        self.create(
            BUTTON,
            text,
            WS_TABSTOP | WINDOW_STYLE((BS_AUTOCHECKBOX | BS_MULTILINE) as u32),
            bounds,
            id,
        )
    }
}
