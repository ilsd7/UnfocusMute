mod launch_config;

use launch_config::LaunchConfig;

use super::constants::MAIN_WINDOW_STYLE;
use super::language_prompt::prompt_initial_language;
use super::message_dialog::{DialogOwner, IssueDialogContent};
use super::runtime_state::MonitorPhase;
use super::single_instance::Handoff;
use super::state::StatusIssue;
use super::theme::refresh_high_contrast;
use super::win32::{
    WindowClass, WindowResources, dispatch_dialog_message, dispatch_message, get_message,
};
use super::window_position::initial_window_placement;
use super::{AppWindow, main_window_should_be_shown, single_instance, window_proc};
use crate::config::AppConfig;
use crate::i18n::{APP_TITLE, Strings};
use crate::windows_app::com::ComApartment;
use crate::windows_app::error::Context;
use crate::windows_app::error::{AppError, Result};
use crate::windows_app::module_instance;
use std::env::args_os;
use std::mem::size_of;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Threading::SetProcessShutdownParameters;
use windows::Win32::UI::Controls::{ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};
use windows::Win32::UI::WindowsAndMessaging::{IDC_ARROW, LoadCursorW, MSG, SW_SHOW, ShowWindow};
use windows::core::PCWSTR;

pub fn run() -> Result<()> {
    // 예전 미리 보기 명령으로 실제 설정을 건드리지 않도록 여기서 종료
    #[cfg(debug_assertions)]
    if args_os().skip(1).any(|arg| arg == "--preview-issue") {
        return Ok(());
    }
    let _com = ComApartment::sta().context("initialize COM apartment")?;
    // Windows 종료 시 대상 앱보다 먼저 음소거를 풀 수 있도록 기본 종료 우선순위(0x280)보다 한 단계 높임
    // 대상 앱이 먼저 끝나 세션에 접근할 수 없으면 음소거가 남을 수 있음
    let _ = unsafe { SetProcessShutdownParameters(0x281, Default::default()) };
    run_window()
}

pub(crate) fn show_startup_error(message: &str) -> Result<()> {
    initialize_common_controls()?;
    let instance = module_instance().context("get startup error module handle")?;
    let resources = unsafe { WindowResources::load(instance) };
    let owner = startup_dialog_owner(resources);
    let strings = owner.language.strings();
    owner
        .issue(&IssueDialogContent {
            title: APP_TITLE,
            summary: strings.startup_error(),
            explanation: Some(strings.startup_error_explanation()),
            detail: Some(message.into()),
            diagnostic_code: Some("startup-failed"),
            allow_ignore: false,
        })
        .map(|_| ())
}

fn startup_dialog_owner(resources: super::win32::WindowResources) -> DialogOwner {
    let config = AppConfig::load_existing().unwrap_or_default();
    DialogOwner {
        hwnd: HWND::default(),
        resources,
        language: config.language,
        theme: config.theme,
    }
}

fn show_startup_notice(
    resources: super::win32::WindowResources,
    body: fn(&Strings) -> &str,
) -> Result<()> {
    let owner = startup_dialog_owner(resources);
    owner.info(APP_TITLE, body(owner.language.strings()))
}

fn run_window() -> Result<()> {
    let names = single_instance::InstanceNames::current();
    let startup = single_instance::acquire(&names)?;
    if matches!(startup, single_instance::Startup::Handled) {
        return Ok(());
    }

    initialize_common_controls()?;

    let instance = module_instance().context("get module handle")?;
    let resources = unsafe { WindowResources::load(instance) };
    let single_instance::Startup::Ready(mut startup_lease) = startup else {
        return show_startup_notice(resources, |strings| strings.startup_in_progress());
    };
    let handoff_source = startup_lease.replacement_window();
    let replacement_pending = handoff_source.is_some();
    if single_instance::first_release_running() {
        startup_lease.release_startup_lock();
        return show_startup_notice(resources, |strings| strings.close_older_version());
    }
    if !startup_lease.ready_for_replacement()? {
        startup_lease.release_startup_lock();
        return show_startup_notice(resources, |strings| strings.close_older_dialog());
    }
    let cursor = unsafe { LoadCursorW(None, IDC_ARROW).context("load cursor")? };
    let class_name = PCWSTR(names.main_window.as_ptr());

    let Some(LaunchConfig {
        config,
        origin,
        issues: initial_issues,
        first_run,
        startup_notice_requested,
    }) = LaunchConfig::load(replacement_pending, |config| unsafe {
        prompt_initial_language(
            &names.first_run_window,
            resources,
            config.language,
            config.theme,
        )
    })?
    else {
        return Ok(());
    };
    let class = unsafe {
        WindowClass::register(
            class_name,
            Some(window_proc::window_proc),
            resources,
            cursor,
        )
    };

    let forced_minimized = args_os().skip(1).any(|arg| arg == "--minimized");
    let start_hidden = single_instance::should_hide_window(
        replacement_pending,
        first_run,
        forced_minimized,
        config.start_minimized,
    );
    let (position, size) = initial_window_placement(&config);
    let mut window = AppWindow::new(config, resources, initial_issues, handoff_source, origin);
    window.sync_committed_startup(None);
    let state = window_proc::WindowState::new(window);
    let app = &state.app;
    let hwnd = unsafe {
        class.create(
            None,
            APP_TITLE,
            MAIN_WINDOW_STYLE,
            [position.x, position.y, size.width, size.height],
            &state,
        )
    }
    .map_err(|error| {
        let detail = app
            .borrow_mut()
            .create_error
            .take()
            .unwrap_or_else(|| error.to_string());
        AppError::from(format!("create main window: {detail}"))
    })?;

    if !state.start_dispatch() {
        return Ok(());
    }
    // 두 버전이 같은 세션을 건드리지 않도록 이전 버전의 복원이 끝난 뒤 감시 시작
    let handoff = startup_lease.finish_replacement(|previous| {
        let reply = single_instance::request_monitor_state(previous, hwnd);
        state.finish_session_end();
        let mut app = app.borrow_mut();
        let ending = app.runtime.live.ending();
        match &mut app.runtime.phase {
            MonitorPhase::WaitingForHandoff { legacy_pause, .. } if !ending => {
                (reply, legacy_pause.take())
            }
            _ => (None, None),
        }
    });
    state.finish_session_end();
    if state.destroyed() {
        return Ok(());
    }
    let ending = app.borrow().runtime.live.ending();
    match handoff {
        Ok(Handoff::Fresh) if !ending => {}
        Ok(Handoff::Replaced(paused)) if !ending => {
            app.borrow_mut().activate_replacement_runtime(paused);
        }
        other => {
            state.destroy_without_quit(hwnd);
            if !ending && let Ok(Handoff::Blocked(previous)) = other {
                single_instance::show_existing_window(previous);
                startup_lease.release_startup_lock();
                return show_startup_notice(resources, |strings| strings.close_older_version());
            }
            return other.map(|_| ());
        }
    }
    state.finish_pending_events();
    let should_show_main_window = {
        let app = app.borrow();
        !app.runtime.live.ending()
            && main_window_should_be_shown(start_hidden, app.tray_added, &app.issues)
    };
    if should_show_main_window {
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
    }
    startup_lease.release_startup_lock();
    if startup_notice_requested && should_show_main_window && {
        let app = app.borrow();
        app.tray_added && !app.issues.contains(StatusIssue::StartupUpdateFailed)
    } {
        let owner = app.borrow().dialog_owner();
        let _ = owner.info(
            APP_TITLE,
            owner.language.strings().first_run_startup_tray_notice(),
        );
    }

    run_messages(&state, hwnd)
}

pub(super) fn run_messages(state: &window_proc::WindowState, hwnd: HWND) -> Result<()> {
    let app = &state.app;
    let mut msg = MSG::default();
    loop {
        state.finish_pending_events();
        match unsafe { get_message(&mut msg) } {
            Ok(true) => {}
            done => {
                if done.is_ok() {
                    state.finish_session_end();
                }
                // 메시지 루프가 먼저 끝나도 창에 state 포인터가 남지 않도록 창부터 정리
                state.destroy_without_quit(hwnd);
                return done.map(|_| ());
            }
        }
        let targets = app.borrow().controls.target_list;
        if super::targets::handle_menu_key(hwnd, targets, &msg) {
            continue;
        }
        // 글자 조합을 마치는 Enter로 앱까지 등록되지 않게 입력기가 먼저 처리
        if app
            .borrow()
            .search
            .picker
            .as_ref()
            .is_some_and(|picker| picker.should_dispatch_to_ime(&msg))
        {
            dispatch_message(&msg);
            continue;
        }
        if app.borrow_mut().handle_pretranslated_message(&msg) {
            continue;
        }
        dispatch_dialog_message(hwnd, &msg);
    }
}

fn initialize_common_controls() -> Result<()> {
    let classes = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };
    if unsafe { InitCommonControlsEx(&classes).as_bool() } {
        refresh_high_contrast();
        Ok(())
    } else {
        Err(AppError::from("initialize common controls"))
    }
}

#[cfg(test)]
mod tests {
    use super::super::state::IssueState;
    use super::*;

    #[test]
    fn startup_critical_issue_forces_the_main_window_visible() {
        let mut critical = IssueState::default();
        critical.set(StatusIssue::ConfigLoadFailed);
        assert!(main_window_should_be_shown(true, true, &critical));

        let mut safe = IssueState::default();
        safe.set(StatusIssue::StartupUpdateFailed);
        assert!(!main_window_should_be_shown(true, true, &safe));
        assert!(main_window_should_be_shown(true, false, &safe));
        assert!(main_window_should_be_shown(false, true, &safe));
    }
}
