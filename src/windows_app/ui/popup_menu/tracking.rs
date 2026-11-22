use super::super::geometry::edges;
use super::super::theme::px;
use super::super::{shapes, win32};
use std::cell::Cell;
use std::mem::size_of;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::CreateRoundRectRgn;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VK_DOWN, VK_RETURN, VK_SHIFT, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CWPSTRUCT, CallNextHookEx, GCW_ATOM, GetClassLongW, GetWindowInfo, HHOOK, MN_GETHMENU,
    SetWindowsHookExW, WH_CALLWNDPROC, WINDOWINFO, WM_NCPAINT, WM_PRINT, WM_PRINTCLIENT,
    WM_WINDOWPOSCHANGED,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EndMenu, HMENU, IsChild, MSG, PostMessageW, WH_GETMESSAGE, WM_KEYDOWN, WM_KEYUP, WM_NULL,
    WM_PAINT,
};
use windows::core::Owned;

const MENU_WINDOW_ATOM: u32 = 0x8000;

#[derive(Clone, Copy)]
struct TrackedMenu {
    menu: HMENU,
    owner: HWND,
    select_first: bool,
    uses_system_colors: bool,
    frame: Option<(HWND, RECT)>,
}

thread_local! {
    static TRACKED_MENU: Cell<Option<TrackedMenu>> = const { Cell::new(None) };
}

pub(super) struct MenuTracking {
    previous: Option<TrackedMenu>,
    _hooks: [Option<Owned<HHOOK>>; 2],
}

impl MenuTracking {
    pub(super) fn install(owner: HWND, menu: HMENU, select_first: bool, themed: bool) -> Self {
        let thread = unsafe { GetCurrentThreadId() };
        let install = |kind, callback| unsafe {
            SetWindowsHookExW(kind, Some(callback), None, thread)
                .ok()
                .map(|hook| Owned::new(hook))
        };
        let frame = themed
            .then(|| install(WH_CALLWNDPROC, on_menu_window_message))
            .flatten();
        let keys = install(WH_GETMESSAGE, on_menu_key);
        Self {
            previous: TRACKED_MENU.replace(Some(TrackedMenu {
                owner,
                menu,
                select_first,
                uses_system_colors: !themed,
                frame: None,
            })),
            // 이전 메뉴 상태를 복원한 뒤 키 훅, 프레임 훅 순서로 해제
            _hooks: [keys, frame],
        }
    }
}

impl Drop for MenuTracking {
    fn drop(&mut self) {
        TRACKED_MENU.set(self.previous);
    }
}

pub(in crate::windows_app::ui) fn finish_incompatible_menu(owner: HWND) {
    if let Some(menu) = TRACKED_MENU.get()
        && menu.owner == owner
        && menu.uses_system_colors != super::theme::high_contrast_is_enabled_or_unknown()
    {
        // 열린 메뉴의 항목 종류와 프레임 훅은 TrackPopupMenu가 끝나야 바꿀 수 있음
        unsafe {
            let _ = EndMenu();
        }
    }
}

pub(in crate::windows_app::ui) fn init_popup(owner: HWND, menu: HMENU) {
    if let Some(mut tracked) = TRACKED_MENU.get()
        && tracked.owner == owner
        && tracked.menu == menu
        && tracked.select_first
    {
        tracked.select_first = false;
        TRACKED_MENU.set(Some(tracked));
        unsafe {
            let _ = PostMessageW(
                Some(owner),
                WM_KEYDOWN,
                WPARAM(usize::from(VK_DOWN.0)),
                LPARAM(1),
            );
        }
    }
}

unsafe extern "system" fn on_menu_key(code: i32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if code >= 0
        && let Some(tracked) = TRACKED_MENU.get()
        && let Some(msg) = unsafe { (lp.0 as *mut MSG).as_mut() }
        && matches!(msg.message, WM_KEYDOWN | WM_KEYUP)
        && (msg.hwnd == tracked.owner
            || unsafe { IsChild(tracked.owner, msg.hwnd) }.as_bool()
            || is_menu_window(msg.hwnd, tracked.menu))
    {
        if msg.wParam.0 == usize::from(VK_TAB.0) {
            let backward = unsafe { GetKeyState(i32::from(VK_SHIFT.0)) } < 0;
            msg.wParam = WPARAM(usize::from(if backward { VK_UP } else { VK_DOWN }.0));
        } else if msg.message == WM_KEYDOWN
            && msg.wParam.0 == usize::from(VK_RETURN.0)
            && msg.lParam.0 & (1 << 30) != 0
        {
            msg.message = WM_NULL;
        }
    }
    unsafe { CallNextHookEx(None, code, wp, lp) }
}

fn is_menu_window(hwnd: HWND, menu: HMENU) -> bool {
    !hwnd.is_invalid()
        && unsafe { GetClassLongW(hwnd, GCW_ATOM) } == MENU_WINDOW_ATOM
        && unsafe { win32::send(hwnd, MN_GETHMENU, 0, 0) }.0 == menu.0 as isize
}

unsafe extern "system" fn on_menu_window_message(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0
        && let Some(tracked) = TRACKED_MENU.get()
    {
        let event = unsafe { &*(lparam.0 as *const CWPSTRUCT) };
        if matches!(
            event.message,
            WM_WINDOWPOSCHANGED | WM_NCPAINT | WM_PAINT | WM_PRINT | WM_PRINTCLIENT
        ) && is_menu_window(event.hwnd, tracked.menu)
        {
            let mut info = WINDOWINFO {
                cbSize: size_of::<WINDOWINFO>() as u32,
                ..Default::default()
            };
            if unsafe { GetWindowInfo(event.hwnd, &mut info) }.is_ok() {
                apply_menu_frame(event.hwnd, tracked, &info);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn apply_menu_frame(hwnd: HWND, tracked: TrackedMenu, info: &WINDOWINFO) {
    let window = info.rcWindow;
    let client = info.rcClient;
    let bounds = edges(
        (client.left - window.left).max(1),
        (client.top - window.top).max(1),
        (client.right - window.left).min(window.right - window.left - 1),
        (client.bottom - window.top).min(window.bottom - window.top - 1),
    );
    let frame = Some((hwnd, bounds));
    if tracked.frame == frame || bounds.right <= bounds.left || bounds.bottom <= bounds.top {
        return;
    }
    let corner_height = 2 * shapes::menu_selection_vertical_inset();
    let region = unsafe {
        CreateRoundRectRgn(
            bounds.left,
            bounds.top,
            bounds.right + 1,
            bounds.bottom + 1,
            px(12).max(2),
            corner_height,
        )
    };
    if !region.0.is_null() {
        // SetWindowRgn 도중에 크기 변경 알림이 다시 올 수 있어 새 영역부터 기록
        TRACKED_MENU.set(Some(TrackedMenu { frame, ..tracked }));
        if !win32::set_region(hwnd, region, true) {
            TRACKED_MENU.set(Some(tracked));
        } else {
            unsafe {
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_BORDER_COLOR,
                    (&DWMWA_COLOR_NONE as *const u32).cast(),
                    size_of::<u32>() as u32,
                );
            }
        }
    }
}
