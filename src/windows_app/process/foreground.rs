use std::mem::size_of;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GA_ROOT, GUITHREADINFO, GetAncestor, GetClassNameW, GetForegroundWindow,
    GetGUIThreadInfo, GetWindowThreadProcessId, IsChild, IsWindowVisible,
};
use windows::core::BOOL;

pub fn foreground_pid(window: HWND) -> Option<u32> {
    observed_foreground_pid(window).or_else(|| window_pid(window))
}

pub(crate) fn observed_foreground_pid(window: HWND) -> Option<u32> {
    let pid = window_pid(window)?;
    // UWP 앱 여럿이 같은 프레임 호스트를 쓸 수 있어 실제 앱의 PID는 창에서 확인
    if window_class_is(window, "ApplicationFrameWindow") {
        return hosted_foreground_pid(window, pid);
    }
    Some(pid)
}

fn window_pid(hwnd: HWND) -> Option<u32> {
    if hwnd.is_invalid() {
        return None;
    }
    window_process(hwnd).map(|(_, pid)| pid)
}

pub(crate) fn window_process(hwnd: HWND) -> Option<(u32, u32)> {
    let mut pid = 0;
    let thread = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    (thread != 0 && pid != 0).then_some((thread, pid))
}

const CORE_WINDOW: &str = "Windows.UI.Core.CoreWindow";

fn window_class_is(hwnd: HWND, expected: &str) -> bool {
    let mut class = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, &mut class) } as usize;
    class[..len].iter().copied().eq(expected.encode_utf16())
}

pub(crate) fn gui_thread_info(thread: u32) -> windows::core::Result<GUITHREADINFO> {
    let mut info = GUITHREADINFO {
        cbSize: size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetGUIThreadInfo(thread, &mut info) }?;
    Ok(info)
}

fn focused_core_window(frame: HWND) -> Option<HWND> {
    let info = gui_thread_info(0).ok()?;
    let focus = if info.hwndFocus.is_invalid() {
        info.hwndActive
    } else {
        info.hwndFocus
    };
    if focus.is_invalid() || focus == frame {
        return None;
    }
    // 전체 화면에서는 CoreWindow가 호스트 창의 자식이 아닐 수 있음
    let core = if window_class_is(focus, CORE_WINDOW) {
        focus
    } else {
        let root = unsafe { GetAncestor(focus, GA_ROOT) };
        if root.is_invalid() || root == focus || !window_class_is(root, CORE_WINDOW) {
            return None;
        }
        root
    };
    let in_frame = unsafe { IsChild(frame, core) }.as_bool();
    let fullscreen = (info.hwndActive == frame || info.hwndActive == core)
        && unsafe { GetAncestor(core, GA_ROOT) } == core;
    (in_frame || fullscreen).then_some(core)
}

struct FrameChildren {
    host_pid: u32,
    core: Option<(HWND, u32)>,
    ambiguous: bool,
}

unsafe extern "system" fn find_core_window(child: HWND, context: LPARAM) -> BOOL {
    let children = unsafe { &mut *(context.0 as *mut FrameChildren) };
    if unsafe { IsWindowVisible(child) }.as_bool()
        && window_class_is(child, CORE_WINDOW)
        && let Some(pid) = window_pid(child).filter(|&pid| pid != children.host_pid)
    {
        if children.core.is_some_and(|(_, previous)| previous != pid) {
            children.ambiguous = true;
            return false.into();
        }
        children.core = Some((child, pid));
    }
    true.into()
}

fn hosted_foreground_pid(frame: HWND, host_pid: u32) -> Option<u32> {
    // 이전 전면 창의 자식은 식별할 수 있지만 현재 키보드 포커스는 그 창의 근거가 될 수 없음
    let is_child = |core| unsafe { IsChild(frame, core) }.as_bool();
    let focus = (unsafe { GetForegroundWindow() } == frame)
        .then(|| focused_core_window(frame))
        .flatten();
    let child = if let Some(core) = focus.filter(|&core| is_child(core)) {
        Some((core, window_pid(core)?))
    } else {
        let mut children = FrameChildren {
            host_pid,
            core: None,
            ambiguous: false,
        };
        unsafe {
            let _ = EnumChildWindows(
                Some(frame),
                Some(find_core_window),
                LPARAM((&raw mut children) as isize),
            );
        }
        if children.ambiguous {
            return None;
        }
        children.core
    };
    let (core, pid) = match child {
        Some((child, pid)) if is_child(child) => (child, pid),
        Some(_) => return None,
        None => {
            let core = focus?;
            let pid = window_pid(core)?;
            (focused_core_window(frame) == Some(core)).then_some((core, pid))?
        }
    };
    let belongs = is_child(core) || unsafe { GetForegroundWindow() } == frame;
    (pid != host_pid && belongs && window_pid(core) == Some(pid)).then_some(pid)
}
