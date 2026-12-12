mod surface;

use surface::handle_window_surface;

use super::app_actions::execute_main_window_action;
use super::constants::*;
use super::runtime_state::MonitorPhase;
use super::tray::TrayEvent;
use super::win32::{Command, default_button_message_result, loword};
use super::window_position::{apply_window_minmax_info, constrain_sizing_rect};
use super::{AppWindow, MainWindowAction, single_instance, win32};
use crate::windows_app::audio::LiveMutes;
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::rc::Rc;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{RDW_ALLCHILDREN, RDW_ERASE, RDW_INVALIDATE, RDW_UPDATENOW};
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Eq, PartialEq)]
enum MainWindowPhase {
    Starting,
    Dispatching,
    Destroyed,
}

pub(super) struct WindowState {
    pub(super) app: RefCell<AppWindow>,
    pub(super) target_bottom_row: Rc<Cell<Option<usize>>>,
    pub(super) target_wheel_remainder: Cell<i32>,
    phase: Cell<MainWindowPhase>,
    live: Rc<LiveMutes>,
    pending_end: Cell<bool>,
    taskbar_created_message: u32,
    pending_tray_restore: Cell<bool>,
}

impl WindowState {
    pub(super) fn new(app: AppWindow) -> Self {
        Self {
            live: app.runtime.live.clone(),
            target_bottom_row: app.target_list.bottom_row.clone(),
            target_wheel_remainder: Cell::new(0),
            app: RefCell::new(app),
            phase: Cell::new(MainWindowPhase::Starting),
            pending_end: Cell::new(false),
            taskbar_created_message: unsafe {
                RegisterWindowMessageW(windows::core::w!("TaskbarCreated"))
            },
            pending_tray_restore: Cell::new(false),
        }
    }

    pub(super) fn destroyed(&self) -> bool {
        self.phase.get() == MainWindowPhase::Destroyed
    }

    pub(super) fn start_dispatch(&self) -> bool {
        if self.destroyed() {
            return false;
        }
        // 구판 인계를 기다리는 동안 창이 닫혀도 WM_DESTROY에서 메시지 루프를 끝낼 수 있게 함
        self.phase.set(MainWindowPhase::Dispatching);
        true
    }

    pub(super) fn destroy_without_quit(&self, hwnd: HWND) {
        if self.destroyed() {
            return;
        }
        // 임시 창을 정리한 뒤에도 같은 스레드에서 시작 오류 대화상자를 열 수 있음
        self.phase.set(MainWindowPhase::Starting);
        unsafe {
            let _ = DestroyWindow(hwnd);
        }
    }

    pub(super) fn finish_pending_events(&self) {
        self.finish_requests(true);
    }

    pub(super) fn finish_session_end(&self) {
        self.finish_requests(false);
    }

    fn request_session_end(&self) -> bool {
        if self.live.end_session() {
            self.pending_end.set(true);
        }
        self.finish_session_end();
        self.pending_end.get()
    }

    pub(super) fn finish_message_loop(&self, hwnd: HWND) {
        if self.destroyed() {
            self.finish_session_end();
            return;
        }
        // WM_CLOSE 없이 WM_QUIT이 오거나 GetMessage가 실패해도 창이 살아 있을 때 복구
        self.request_session_end();
        self.app.borrow_mut().remove_tray_icon();
        self.destroy_without_quit(hwnd);
    }

    fn finish_requests(&self, include_tray: bool) {
        let restore_tray = include_tray && self.pending_tray_restore.get();
        if (restore_tray || self.pending_end.get())
            && let Ok(mut app) = self.app.try_borrow_mut()
        {
            if restore_tray && self.pending_tray_restore.replace(false) && !self.live.ending() {
                app.restore_tray_icon();
            }
            if self.pending_end.replace(false) {
                let _ = app.stop_runtime_for_exit();
            }
        }
    }
}

// WM_ENDSESSION에서는 관리 중인 세션의 음소거부터 해제
// COM 호출 중에 창 상태를 빌릴 수 없으면 나머지 종료 처리는 뒤로 미룸
struct SessionEndDispatch<'a>(&'a WindowState);
impl Drop for SessionEndDispatch<'_> {
    fn drop(&mut self) {
        self.0.finish_session_end();
    }
}

pub(super) unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        unsafe { win32::bind_window_data(hwnd, lparam) };
        return HANDLED;
    }
    if let Some(result) = unsafe { handle_window_surface(hwnd, message, wparam, lparam) } {
        return result;
    }
    let ptr = win32::window_data(hwnd).cast::<WindowState>();
    match unsafe { ptr.as_ref() } {
        Some(state) if message != WM_NCDESTROY => {
            return unsafe { state.dispatch(hwnd, message, wparam, lparam) };
        }
        Some(_) => win32::clear_window_data(hwnd),
        None => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

const HANDLED: LRESULT = LRESULT(1);
const DONE: LRESULT = LRESULT(0);
const HANDOFF_REJECTED: LRESULT = LRESULT(-1);

impl WindowState {
    unsafe fn dispatch(&self, hwnd: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        if self.dispatch_lifecycle(hwnd, message) {
            return DONE;
        }
        let default = || unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
        let ending = self.live.ending();
        let _on_return = (!ending).then(|| SessionEndDispatch(self));
        let Some(mut app) = (!ending).then(|| self.app.try_borrow_mut().ok()).flatten() else {
            return match message {
                WM_REQUEST_HANDOFF_STATE => HANDOFF_REJECTED,
                _ if ending => default(),
                WM_CLOSE | WM_COMMAND if message == WM_CLOSE || wparam.0 == ID_QUIT as usize => {
                    let _ = unsafe { PostMessageW(Some(hwnd), message, wparam, lparam) };
                    DONE
                }
                _ => unsafe { win32::defer_reentrant_owner_draw(hwnd, message, lparam) }
                    .unwrap_or_else(default),
            };
        };
        if let Some(result) = default_button_message_result(message, wparam, &app.default_button_id)
        {
            return result;
        }

        if message == WM_COPYDATA {
            // 구판이 정상 종료하면서 직접 음소거를 풀도록 세션 인계 요청에는 0을 반환
            if let MonitorPhase::WaitingForHandoff {
                previous,
                legacy_pause,
            } = &mut app.runtime.phase
                && *previous == HWND(wparam.0 as _)
            {
                unsafe { single_instance::update_legacy_pause(lparam, legacy_pause) };
            }
            return DONE;
        }
        if message == WM_REQUEST_HANDOFF_STATE {
            let successor = HWND(wparam.0 as *mut c_void);
            let result = if !app.runtime.active()
                || !single_instance::handoff_successor_is_valid(successor)
                || !app.retry_pending_config_save()
            {
                HANDOFF_REJECTED
            } else if app.runtime.paused {
                LRESULT(single_instance::MONITOR_PAUSED as isize)
            } else {
                LRESULT(single_instance::MONITOR_RUNNING as isize)
            };
            return result;
        }
        use MainWindowAction::*;
        let action = match message {
            WM_COMMAND => {
                let command = Command::from_message(wparam, lparam);
                if command.id == ID_SHOW && command.notification == 0 {
                    Some(ShowMainWindow)
                } else {
                    app.command(command)
                }
            }
            WM_CONTEXTMENU if HWND(wparam.0 as _) == app.controls.target_list => app
                .prepare_target_context_menu(lparam)
                .map(ShowTargetContextMenu),
            WM_CLOSE => {
                app.hide_process_results();
                if app.settings_window_open {
                    None
                } else if app.config.hide_to_tray_on_close {
                    app.prepare_hide_to_tray().then_some(HideToTray)
                } else {
                    Some(Close)
                }
            }
            WM_TRAY_ICON => TrayEvent::from_callback(lparam).map(|event| match event {
                TrayEvent::Activate => ShowMainWindow,
                TrayEvent::Menu => ShowTrayMenu(app.prepare_tray_menu()),
            }),
            _ => {
                let result = unsafe { dispatch_window_message(app, hwnd, message, wparam, lparam) };
                return result.unwrap_or_else(default);
            }
        };
        drop(app);
        if let Some(action) = action
            && !self.live.ending()
        {
            execute_main_window_action(&self.app, action);
        }
        DONE
    }

    fn dispatch_lifecycle(&self, hwnd: HWND, message: u32) -> bool {
        let wake = match message {
            WM_ENDSESSION => self.request_session_end(),
            WM_DESTROY => {
                self.pending_tray_restore.set(false);
                if self.phase.replace(MainWindowPhase::Destroyed) == MainWindowPhase::Dispatching {
                    unsafe { PostQuitMessage(0) };
                }
                if let Ok(mut app) = self.app.try_borrow_mut() {
                    let app = &mut *app;
                    app.target_list.clear_descriptions(app.controls.target_list);
                    app.runtime.audio = None;
                }
                false
            }
            msg if msg != 0 && msg == self.taskbar_created_message => {
                let was_pending = self.pending_tray_restore.replace(true);
                self.finish_pending_events();
                !was_pending && self.pending_tray_restore.get()
            }
            _ => {
                self.finish_requests(matches!(message, WM_NULL | WM_TIMER));
                return false;
            }
        };
        if wake {
            // 대화상자 안에서도 밀린 종료 처리와 트레이 복원을 다시 시도
            let _ = win32::post(hwnd, WM_NULL);
        }
        true
    }
}

unsafe fn dispatch_window_message(
    mut app: std::cell::RefMut<'_, AppWindow>,
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    match message {
        WM_CREATE => {
            if let Err(error) = unsafe { app.on_create(hwnd) } {
                app.create_error = Some(error.into_owned());
                return Some(LRESULT(-1));
            }
        }
        WM_TIMER => {
            app.timer_tick(wparam.0);
        }
        WM_MONITOR_CHANGED => app.process_monitor_changes(false),
        WM_PROCESS_SEARCH_RESULT_CHOSEN => {
            app.commit_process_result(wparam.0);
        }
        WM_REFRESH_THEME_VISUALS => {
            drop(app);
            let _ = super::win32::redraw(
                hwnd,
                None,
                RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN | RDW_UPDATENOW,
            );
        }
        WM_SHOW_PROCESS_RESULTS => {
            let request = app
                .search
                .picker
                .as_ref()
                .and_then(|picker| picker.prepare_show_popup());
            drop(app);
            if let Some(request) = request {
                request.show();
            }
        }
        WM_SETTINGCHANGE | WM_THEMECHANGED | WM_SYSCOLORCHANGE => {
            if message == WM_SETTINGCHANGE && wparam.0 == SPI_SETWORKAREA.0 as usize {
                app.update_window_placement(true);
            }
            super::theme::refresh_high_contrast();
            super::popup_menu::finish_incompatible_menu(hwnd);
            app.refresh_system_theme();
            return None;
        }
        WM_MEASUREITEM => return app.measure_item(lparam).then_some(HANDLED),
        WM_DRAWITEM => return app.draw_item(lparam).then_some(HANDLED),
        WM_SHOWWINDOW => {
            let visible = wparam.0 != 0 && !app.minimized;
            app.update_search_visibility(visible);
        }
        WM_ACTIVATE if loword(wparam.0 as u32) as u32 == WA_INACTIVE => {
            let activated_window = HWND(lparam.0 as *mut c_void);
            if !app.is_process_results_window(activated_window) {
                app.hide_process_results();
            }
            return None;
        }
        WM_LBUTTONDOWN => {
            if !app.click_search_frame(super::geometry::lparam_point(lparam)) {
                app.background_click();
            }
        }
        WM_GETMINMAXINFO if lparam.0 != 0 => {
            let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            apply_window_minmax_info(hwnd, info);
        }
        WM_SIZING if lparam.0 != 0 => {
            let rect = unsafe { &mut *(lparam.0 as *mut RECT) };
            constrain_sizing_rect(hwnd, wparam.0, rect);
            return Some(HANDLED);
        }
        WM_MOVE => {
            app.update_window_placement(false);
        }
        WM_DISPLAYCHANGE | WM_ENABLE => {
            app.update_window_placement(true);
            return None;
        }
        WM_ENTERSIZEMOVE => {
            app.hide_process_results();
            app.interactive_resize = true;
        }
        WM_EXITSIZEMOVE => {
            app.interactive_resize = false;
            app.update_window_placement(true);
            app.save_window_placement();
        }
        WM_SIZE if wparam.0 == SIZE_MINIMIZED as usize => {
            app.minimized = true;
            app.update_search_visibility(false);
        }
        WM_SIZE => {
            if std::mem::take(&mut app.minimized) && unsafe { IsWindowVisible(hwnd).as_bool() } {
                app.update_search_visibility(true);
            }
            app.update_window_placement(true);
        }
        WM_CTLCOLORSTATIC => {
            return Some(app.static_control_color(wparam));
        }
        _ => return None,
    }
    Some(DONE)
}

#[cfg(test)]
mod tests;
