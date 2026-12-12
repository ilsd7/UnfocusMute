use super::issues::IssueContext;
use super::runtime_state::MonitorPhase;
use super::state::StatusIssue;
use super::theme::apply_window_theme;
use super::timers::TimerUpdate;
use super::window_position::{
    current_logical_window_size, oversized_main_window_bounds, visible_window_position,
    work_area_rect,
};
use super::{AppWindow, IssueDialogRequest};
use crate::windows_app::error::Result;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic};

impl AppWindow {
    pub(super) unsafe fn on_create(&mut self, hwnd: HWND) -> Result<()> {
        self.hwnd = hwnd;
        apply_window_theme(hwnd);
        self.resources.apply_icons(hwnd);

        unsafe {
            self.create_controls()?;
        }
        self.update_window_placement(false);
        self.refresh_text();
        if self.runtime.active() {
            self.update_timers(TimerUpdate::RestartAll);
            self.tick();
        }
        Ok(())
    }

    pub(super) fn activate_replacement_runtime(&mut self, paused: bool) {
        self.runtime.phase = MonitorPhase::Active;
        self.runtime.paused = paused;
        self.last_status = None;
        let reload = self.config_store.reload_now();
        self.apply_config_reload(reload);
        if self.runtime.live.ending() {
            return;
        }
        self.update_timers(TimerUpdate::RestartAll);
        self.tick();
    }

    pub(super) fn stop_runtime_for_exit(&mut self) -> Option<StatusIssue> {
        self.runtime.deactivate();
        self.clear_timers();
        if self.runtime.waiting_for_handoff() {
            self.runtime.foreground_hook = None;
            return None;
        }
        // 로그오프 직전에 설정을 다시 읽을 수 있게 됐다면 그 복구 기록까지 반영
        self.save_window_placement();
        let restore_issue = self.restore_managed_mutes();
        let save_issue = if self.config_store.pending.is_some() && !self.save_config() {
            StatusIssue::in_mask(self.issues.visible_mask() & StatusIssue::CONFIG_ERRORS).next()
        } else {
            None
        };
        restore_issue.or(save_issue).or_else(|| {
            let issue = StatusIssue::MuteRestoreIncomplete;
            self.issues.contains(issue).then_some(issue)
        })
    }

    pub(super) fn prepare_for_destroy(&mut self) -> Option<IssueDialogRequest> {
        let warning = self
            .stop_runtime_for_exit()
            .map(|issue| self.issue_message_request(issue, IssueContext::Exit));
        self.remove_tray_icon();
        warning
    }

    pub(super) fn update_window_placement(&mut self, mut rescale: bool) {
        let mut rect = RECT::default();
        // 열린 대화상자도 같은 배율을 쓰므로 닫힌 뒤에 메인 창 배율을 조정
        if unsafe {
            !IsWindowEnabled(self.hwnd).as_bool()
                || IsIconic(self.hwnd).as_bool()
                || GetWindowRect(self.hwnd, &mut rect).is_err()
        } {
            return;
        }
        let area = work_area_rect(self.hwnd);
        // 드래그가 끝난 화면에 창이 다 들어가야 같은 배율로 여는 설정과 메모 창도 사용할 수 있음
        if !self.interactive_resize
            && let Some(fit) = oversized_main_window_bounds(rect, area)
            && super::geometry::position_pixels(
                self.hwnd,
                super::geometry::pixel_bounds(fit),
                None,
                Default::default(),
            )
            .is_ok()
        {
            rect = fit;
            rescale = true;
        }
        if rescale {
            self.rescale_ui_to_window();
        }
        if let Some(position) = visible_window_position(rect, area) {
            self.config_store.observe_window_placement(
                &mut self.config,
                position,
                current_logical_window_size(),
            );
        }
    }

    pub(super) fn save_window_placement(&mut self) {
        self.reload_config_if_changed();
        if self.config_store.can_repair_rejected_file()
            || (!self.issues.config_load_failed()
                && self.config_store.window_placement_dirty(&self.config))
        {
            self.save_config();
        }
    }

    pub(super) fn background_click(&mut self) {
        // 빈 곳을 클릭해 열린 목록을 닫을 때는 검색란의 포커스 테두리 유지
        if self.dismiss_open_process_results() {
            return;
        }
        self.clear_target_selection();
        super::win32::focus(self.hwnd);
    }
}
