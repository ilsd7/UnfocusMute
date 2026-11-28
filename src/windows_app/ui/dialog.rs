mod surface;
use super::checkbox::HostSurface;
use super::modal_window::{ModalOwner, run_modal_message_loop};
use super::theme::{active_palette, apply_window_theme, px};
pub(super) use super::win32::Command;
use super::win32::{
    ControlParent, WindowClass, WindowResources, bind_window_data, clear_window_data,
    control_paint_message, default_button_message_result, defer_reentrant_owner_draw,
    themed_control_color, window_data, window_size_for_client_area,
};
use super::window_position::dialog_position;
use crate::windows_app::error::{Context, Result};
use std::{
    cell::{Cell, RefCell},
    ffi::c_void,
};
pub(super) use surface::{BUTTON_GAP, BUTTON_HEIGHT, DialogButtons, DialogSurface};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;

pub(super) const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_CLIPCHILDREN.0);

pub(super) fn window_size(client: (i32, i32)) -> (i32, i32) {
    window_size_for_client_area(px(client.0), px(client.1), STYLE, WINDOW_EX_STYLE(0))
}

pub(super) struct DialogClass {
    pub(super) name: PCWSTR,
    pub(super) cursor_error: &'static str,
    pub(super) create_error: &'static str,
    pub(super) default_button: Option<i32>,
    pub(super) icons: DialogIcons,
    pub(super) checkboxes: Option<HostSurface>,
}

pub(super) enum DialogCommand {
    Unhandled,
    Handled,
    // 같은 창에 메시지가 다시 올 수 있어 대화상자 상태를 빌린 동안에는 실행을 미룸
    AfterBorrow(Box<dyn FnOnce()>),
}

impl DialogCommand {
    pub(super) fn finish(self) -> bool {
        match self {
            Self::Unhandled => false,
            Self::Handled => true,
            Self::AfterBorrow(run) => {
                run();
                true
            }
        }
    }
}

pub(super) trait Dialog {
    fn class(&self) -> DialogClass;
    fn draw(&self, _: &DRAWITEMSTRUCT) -> Option<bool> {
        None
    }
    unsafe fn create_controls(&mut self, parent: ControlParent) -> Result<()>;
    fn command(&mut self, _hwnd: HWND, _command: Command) -> DialogCommand {
        DialogCommand::Unhandled
    }

    fn edit_surface(&mut self) -> Option<&mut DialogSurface> {
        None
    }

    fn theme_changed(&mut self, hwnd: HWND) {
        if let Some(surface) = self.edit_surface() {
            surface.refresh(hwnd);
        }
    }

    fn erase(&mut self, hwnd: HWND, dc: HDC) -> bool {
        self.edit_surface()
            .is_some_and(|surface| surface.erase(hwnd, dc))
    }

    fn control_color(&self, _dc: HDC, _child: HWND, _is_edit: bool) -> Option<LRESULT> {
        None
    }

    fn handle(
        &mut self,
        _hwnd: HWND,
        _message: u32,
        _wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Option<LRESULT> {
        None
    }
}

pub(super) enum DialogIcons {
    ClassOnly,
    BeforeControls,
    AfterControls,
}

/// 창 프로시저가 host를 참조하므로 스택의 host보다 창이 먼저 정리돼야 함
struct DialogWindow<'host, 'state> {
    hwnd: HWND,
    host: &'host DialogHost<'state>,
    owner: Option<ModalOwner>,
}

struct DialogHost<'a> {
    state: &'a RefCell<dyn Dialog + 'a>,
    default_button: Option<Cell<i32>>,
    checkboxes: Option<HostSurface>,
}

pub(super) fn run_dialog<'a>(
    state: &'a RefCell<dyn Dialog + 'a>,
    parent: Option<HWND>,
    resources: WindowResources,
    title: &str,
    client: (i32, i32),
    finished: &mut dyn FnMut(HWND) -> bool,
) -> Result<()> {
    let instance = resources.instance;
    let spec = state.borrow().class();
    let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.context(spec.cursor_error)?;
    let class = unsafe { WindowClass::register(spec.name, Some(dialog_proc), resources, cursor) };
    let (w, h) = window_size(client);
    let position = dialog_position(parent, w, h);
    let owner = parent.map(ModalOwner::capture);
    let host = DialogHost {
        state,
        checkboxes: spec.checkboxes,
        default_button: spec.default_button.map(Cell::new),
    };
    let hwnd = unsafe { class.create(parent, title, STYLE, [position.x, position.y, w, h], &host) }
        .context(spec.create_error)?;
    let mut window = DialogWindow {
        hwnd,
        host: &host,
        owner,
    };
    {
        let mut dialog = state.borrow_mut();
        apply_window_theme(hwnd);
        if matches!(spec.icons, DialogIcons::BeforeControls) {
            resources.apply_icons(hwnd);
        }
        unsafe { dialog.create_controls(ControlParent { hwnd, instance }) }?;
    }
    if matches!(spec.icons, DialogIcons::AfterControls) {
        resources.apply_icons(hwnd);
    }
    unsafe { run_modal_message_loop(window.owner.as_mut(), hwnd, finished) }
}

impl Drop for DialogWindow<'_, '_> {
    fn drop(&mut self) {
        let destroy = || {
            if window_data(self.hwnd) == std::ptr::from_ref(self.host).cast() {
                let _ = unsafe { DestroyWindow(self.hwnd) };
            }
        };
        if let Some(owner) = self.owner.take() {
            owner.close_dialog(self.hwnd, destroy);
        } else {
            destroy();
        }
    }
}

unsafe extern "system" fn dialog_proc(hwnd: HWND, message: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let default = || unsafe { DefWindowProcW(hwnd, message, wp, lp) };
    if message == WM_NCCREATE {
        unsafe { bind_window_data(hwnd, lp) };
        return default();
    }
    let Some(host) = (unsafe { window_data(hwnd).cast::<DialogHost>().as_ref() }) else {
        return default();
    };
    let theme_changed = matches!(
        message,
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE
    );
    if theme_changed {
        super::theme::refresh_high_contrast();
    }
    if let Some(result) = unsafe { control_paint_message(hwnd, message, wp, lp, host.checkboxes) } {
        return result;
    }
    match message {
        WM_CTLCOLORBTN if !super::theme::high_contrast_is_enabled_or_unknown() => {
            let palette = active_palette();
            let background = host
                .checkboxes
                .unwrap_or(HostSurface::Page)
                .background(&palette);
            if let Some(color) = themed_control_color(HDC(wp.0 as _), palette.text, background) {
                return color;
            }
        }
        _ => {}
    }
    if message == WM_NCDESTROY {
        clear_window_data(hwnd);
    }
    let Ok(mut state) = host.state.try_borrow_mut() else {
        return unsafe { defer_reentrant_owner_draw(hwnd, message, lp) }.unwrap_or_else(default);
    };
    if let Some(result) = host
        .default_button
        .as_ref()
        .and_then(|id| default_button_message_result(message, wp, id))
    {
        return result;
    }
    if message == WM_DRAWITEM
        && let Some(item) = unsafe { (lp.0 as *const DRAWITEMSTRUCT).as_ref() }
    {
        let painted = super::memory_bitmap::paint_item(item, |item| state.draw(item));
        drop(state);
        return painted.map_or_else(default, |done| LRESULT(isize::from(done)));
    }
    match message {
        _ if theme_changed => {
            state.theme_changed(hwnd);
            None
        }
        WM_ERASEBKGND => state
            .erase(hwnd, HDC(wp.0 as *mut c_void))
            .then_some(LRESULT(1)),
        WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => state.control_color(
            HDC(wp.0 as *mut c_void),
            HWND(lp.0 as *mut c_void),
            message == WM_CTLCOLOREDIT,
        ),
        WM_CLOSE | WM_COMMAND => {
            let command = if message == WM_CLOSE {
                WPARAM(IDCANCEL.0 as usize)
            } else {
                wp
            };
            let reply = state.command(hwnd, Command::from_message(command, lp));
            drop(state);
            reply.finish().then_some(LRESULT(0))
        }
        _ => {
            let result = state.handle(hwnd, message, wp, lp);
            drop(state);
            return result.unwrap_or_else(default);
        }
    }
    .unwrap_or_else(default)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_app::module_instance;
    use windows::core::w;

    const CONTROL_ERROR: &str = "test control creation failed";

    #[derive(Default)]
    struct FailingDialog {
        hwnd: HWND,
        child: HWND,
    }

    impl Dialog for FailingDialog {
        fn class(&self) -> DialogClass {
            DialogClass {
                name: w!("UnfocusMute.Test.FailingDialog"),
                cursor_error: "load cursor",
                create_error: "create dialog",
                default_button: None,
                icons: DialogIcons::ClassOnly,
                checkboxes: None,
            }
        }

        unsafe fn create_controls(&mut self, controls: ControlParent) -> Result<()> {
            self.hwnd = controls.hwnd;
            self.child = controls.label("", WINDOW_STYLE(0), [0; 4])?;
            Err(CONTROL_ERROR.into())
        }
    }

    #[test]
    fn failed_control_creation_preserves_the_error_and_destroys_partial_windows() {
        let state = RefCell::new(FailingDialog::default());
        let instance = module_instance().unwrap();
        let error = run_dialog(
            &state,
            Some(HWND_MESSAGE),
            WindowResources {
                instance,
                ..Default::default()
            },
            "",
            (32, 32),
            &mut |_| unreachable!("message loop after control creation failed"),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), CONTROL_ERROR);
        let dialog = state.into_inner();
        for hwnd in [dialog.hwnd, dialog.child] {
            assert!(!hwnd.is_invalid());
            assert!(!unsafe { IsWindow(Some(hwnd)) }.as_bool());
        }
    }
}
