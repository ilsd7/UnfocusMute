use super::super::prelude::*;
use super::super::theme;
use super::Menu;
use std::cell::Cell;
use std::mem::size_of;
use windows::Win32::Graphics::Dwm::{DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE};
use windows::Win32::System::Threading::GetCurrentThreadId;

const MENU_WINDOW_ATOM: u32 = 0x8000;

#[derive(Clone, Copy)]
struct TrackedMenu {
    menu: HMENU,
    owner: HWND,
    select_first: bool,
    kind: Menu,
    high_contrast: bool,
    frame: Option<(HWND, RECT)>,
}

thread_local! {
    static TRACKED_MENU: Cell<Option<TrackedMenu>> = const { Cell::new(None) };
    static TRAY_FONT: UiFont = UiFont::tray_menu();
}

pub(super) struct MenuTracking {
    previous: Option<TrackedMenu>,
    _hooks: [Option<Owned<HHOOK>>; 2],
}

impl MenuTracking {
    pub(super) fn install(
        owner: HWND,
        menu: HMENU,
        select_first: bool,
        kind: Menu,
        high_contrast: bool,
    ) -> Self {
        let thread = unsafe { GetCurrentThreadId() };
        let install = |kind, callback| unsafe {
            SetWindowsHookExW(kind, Some(callback), None, thread)
                .ok()
                .map(|hook| Owned::new(hook))
        };
        let frame = install(WH_CALLWNDPROC, on_menu_window_message);
        let keys = install(WH_GETMESSAGE, on_menu_key);
        Self {
            previous: TRACKED_MENU.replace(Some(TrackedMenu {
                owner,
                menu,
                select_first,
                kind,
                high_contrast,
                frame: None,
            })),
            // 이전 메뉴 상태를 복원한 뒤 키 훅, 프레임 훅 순서로 해제
            _hooks: [keys, frame],
        }
    }
}

impl Drop for MenuTracking {
    fn drop(&mut self) {
        if let Some(menu) = TRACKED_MENU.replace(self.previous)
            && let Some((hwnd, _)) = menu.frame
        {
            menu.kind.edge().close(hwnd);
        }
    }
}

pub(in super::super) fn finish_incompatible_menu(owner: HWND) {
    if let Some(menu) = TRACKED_MENU.get()
        && menu.owner == owner
        && menu.high_contrast != theme::high_contrast_is_enabled_or_unknown()
    {
        unsafe {
            let _ = EndMenu();
        }
    }
}

pub(in super::super) fn init_popup(owner: HWND, menu: HMENU) {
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

pub(super) fn metrics(body: HGDIOBJ) -> (HGDIOBJ, fn(i32) -> i32) {
    // 메뉴가 떠 있는 동안에도 본창은 원래 배율로 다시 그릴 수 있어야 함
    if TRACKED_MENU
        .get()
        .is_some_and(|menu| matches!(menu.kind, Menu::Tray))
    {
        (TRAY_FONT.with(UiFont::handle), theme::system_px)
    } else {
        (body, px)
    }
}

fn is_menu_window(hwnd: HWND, menu: HMENU) -> bool {
    !hwnd.is_invalid()
        && unsafe { GetClassLongW(hwnd, GCW_ATOM) } == MENU_WINDOW_ATOM
        && unsafe { win32::send(hwnd, MN_GETHMENU, 0, 0) }.0 == menu.0 as isize
}

pub(super) fn can_show_targets(hwnd: HWND) -> bool {
    unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() }
}

fn owner_unavailable(event: &CWPSTRUCT) -> bool {
    match event.message {
        WM_ACTIVATE => win32::loword(event.wParam.0 as u32) as u32 == WA_INACTIVE,
        WM_ACTIVATEAPP | WM_SHOWWINDOW => event.wParam.0 == 0,
        WM_DESTROY => true,
        WM_SIZE => event.wParam.0 == SIZE_MINIMIZED as usize,
        WM_WINDOWPOSCHANGED => !can_show_targets(event.hwnd),
        _ => false,
    }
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
        let hwnd = event.hwnd;
        match event.message {
            _ if hwnd == tracked.owner => {
                if matches!(tracked.kind, Menu::Targets) && owner_unavailable(event) {
                    unsafe {
                        let _ = EndMenu();
                    }
                }
            }
            _ if tracked.high_contrast => {}
            WM_WINDOWPOSCHANGING if is_menu_window(hwnd, tracked.menu) => {
                if let Some(pos) = unsafe { (event.lParam.0 as *const WINDOWPOS).as_ref() } {
                    tracked.kind.edge().changing(hwnd, tracked.owner, pos.flags);
                }
            }
            WM_DESTROY if tracked.frame.is_some_and(|frame| frame.0 == hwnd) => {
                tracked.kind.edge().close(hwnd);
            }
            WM_WINDOWPOSCHANGED | WM_NCPAINT | WM_PAINT | WM_PRINT | WM_PRINTCLIENT
                if is_menu_window(hwnd, tracked.menu) =>
            {
                apply_menu_frame(hwnd, tracked, event.message == WM_WINDOWPOSCHANGED);
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn apply_menu_frame(hwnd: HWND, tracked: TrackedMenu, positioned: bool) {
    let mut info = WINDOWINFO {
        cbSize: size_of::<WINDOWINFO>() as u32,
        ..Default::default()
    };
    if unsafe { GetWindowInfo(hwnd, &mut info) }.is_err() {
        return;
    }
    let window = info.rcWindow;
    let client = info.rcClient;
    let bounds = edges(
        (client.left - window.left).max(1),
        (client.top - window.top).max(1),
        (client.right - window.left).min(window.right - window.left - 1),
        (client.bottom - window.top).min(window.bottom - window.top - 1),
    );
    let frame = Some((hwnd, bounds));
    if bounds.right <= bounds.left || bounds.bottom <= bounds.top {
        return;
    }
    let edge = tracked.kind.edge();
    if tracked.frame != frame {
        // SetWindowRgn 도중에 크기 변경 알림이 다시 올 수 있어 새 영역부터 기록
        TRACKED_MENU.set(Some(TrackedMenu { frame, ..tracked }));
        if !edge.clip(hwnd, bounds, true) {
            TRACKED_MENU.set(Some(tracked));
            return;
        }
        win32::set_dwm_u32(hwnd, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE);
    }
    if positioned && info.dwStyle.contains(WS_VISIBLE) {
        edge.place(hwnd, bounds, window);
    }
}
