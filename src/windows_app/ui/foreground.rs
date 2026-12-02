use super::constants::WM_MONITOR_CHANGED;
use crate::windows_app::error::{AppError, Result};
use crate::windows_app::process;
use std::cell::RefCell;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_SYSTEM_FOREGROUND, GetForegroundWindow, WINEVENT_OUTOFCONTEXT,
};

pub(super) struct ForegroundEventHook {
    hook: HWINEVENTHOOK,
}

#[derive(Clone, Default)]
pub(super) struct ForegroundChanges {
    latest: Option<(HWND, Option<u32>)>,
    earlier: Vec<u32>,
}

impl ForegroundChanges {
    pub(super) fn is_empty(&self) -> bool {
        self.latest.is_none()
    }

    fn record(&mut self, window: HWND, pid: Option<u32>) {
        let previous = self.latest.replace((window, pid)).and_then(|(_, pid)| pid);
        if previous != pid {
            push_observed_pid(&mut self.earlier, previous);
        }
    }

    pub(super) fn finish(
        mut self,
        current: HWND,
        resolve: impl FnOnce(HWND) -> Option<u32>,
    ) -> (Option<u32>, Vec<u32>) {
        if let Some((window, Some(pid))) = self.latest
            && window == current
        {
            return (Some(pid), self.earlier);
        }
        push_observed_pid(&mut self.earlier, self.latest.and_then(|(_, pid)| pid));
        (resolve(current), self.earlier)
    }

    pub(super) fn observed_for_restore(self) -> Vec<u32> {
        self.observed_through(
            unsafe { GetForegroundWindow() },
            process::observed_foreground_pid,
        )
    }

    fn observed_through(
        self,
        current: HWND,
        resolve: impl FnOnce(HWND) -> Option<u32>,
    ) -> Vec<u32> {
        let (pid, mut observed) = self.finish(current, resolve);
        push_observed_pid(&mut observed, pid);
        observed
    }
}

fn push_observed_pid(observed: &mut Vec<u32>, pid: Option<u32>) {
    if let Some(pid) = pid.filter(|pid| observed.last() != Some(pid)) {
        observed.push(pid);
    }
}

#[derive(Default)]
struct HookEvents {
    hook: HWINEVENTHOOK,
    target: HWND,
    posted: bool,
    changes: ForegroundChanges,
}

// OUTOFCONTEXT 콜백은 훅을 설치한 UI 스레드에서 순서대로 전달됨
thread_local! { static EVENTS: RefCell<HookEvents> = RefCell::default(); }

impl ForegroundEventHook {
    pub(super) fn has_pending() -> bool {
        EVENTS.with_borrow(|events| !events.changes.is_empty())
    }

    pub(super) fn pending() -> ForegroundChanges {
        EVENTS.with_borrow(|events| events.changes.clone())
    }

    pub(super) fn take_pending() -> ForegroundChanges {
        EVENTS.with_borrow_mut(|events| {
            events.posted = false;
            std::mem::take(&mut events.changes)
        })
    }

    pub(super) unsafe fn new(hwnd: HWND) -> Result<Self> {
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(foreground_event_proc),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        };
        if hook.0.is_null() {
            return Err(AppError::from(
                "SetWinEventHook(EVENT_SYSTEM_FOREGROUND) returned NULL",
            ));
        }
        EVENTS.replace(HookEvents {
            hook,
            target: hwnd,
            ..Default::default()
        });
        Ok(Self { hook })
    }
}

impl Drop for ForegroundEventHook {
    fn drop(&mut self) {
        // 종료나 일시 중지에서도 이미 전달된 이탈은 마지막 복구 전에 확인
        EVENTS.with_borrow_mut(|events| events.hook = HWINEVENTHOOK::default());
        unsafe {
            let _ = UnhookWinEvent(self.hook);
        }
    }
}

unsafe extern "system" fn foreground_event_proc(
    hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _object_id: i32,
    _child_id: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if event != EVENT_SYSTEM_FOREGROUND || hwnd == HWND::default() {
        return;
    }

    let pid = process::observed_foreground_pid(hwnd);
    let target = EVENTS.with_borrow_mut(|events| {
        if events.hook != hook {
            return None;
        }
        events.changes.record(hwnd, pid);
        (!std::mem::replace(&mut events.posted, true)).then_some(events.target)
    });
    if let Some(target) = target
        && super::win32::post(target, WM_MONITOR_CHANGED).is_err()
    {
        EVENTS.with_borrow_mut(|events| events.posted = false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_batch_keeps_intermediate_processes_and_reuses_the_final_window() {
        let window = |id: usize| HWND(id as _);
        let mut events = ForegroundChanges::default();
        events.record(window(1), Some(10));
        assert_eq!(
            events.finish(window(1), |_| unreachable!()),
            (Some(10), vec![])
        );

        let mut events = ForegroundChanges::default();
        for (hwnd, pid) in [(1, 10), (2, 10), (3, 20), (1, 10)] {
            events.record(window(hwnd), Some(pid));
        }
        EVENTS.with_borrow_mut(|pending| pending.changes = events);
        assert_eq!(
            ForegroundEventHook::pending().observed_through(window(1), |_| unreachable!()),
            [10, 20, 10]
        );
        assert_eq!(
            ForegroundEventHook::take_pending().finish(window(1), |_| unreachable!()),
            (Some(10), vec![10, 20])
        );

        let mut events = ForegroundChanges::default();
        events.record(window(3), Some(20));
        assert_eq!(events.finish(window(1), |_| Some(10)), (Some(10), vec![20]));
    }

    #[test]
    fn final_restore_includes_the_current_window_before_its_hook_event_arrives() {
        let game = HWND(1 as _);
        let other = HWND(2 as _);
        let mut events = ForegroundChanges::default();
        assert_eq!(events.clone().observed_through(other, |_| Some(20)), [20]);

        events.record(game, Some(10));
        for (current, expected) in [
            (Some(20), &[10, 20][..]),
            (Some(10), &[10][..]),
            (None, &[10][..]),
        ] {
            assert_eq!(
                events.clone().observed_through(other, |_| current),
                expected
            );
        }
        assert_eq!(events.observed_through(game, |_| unreachable!()), [10]);
    }
}
