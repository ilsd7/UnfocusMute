mod launch_config;
use super::prelude::*;

use launch_config::LaunchConfig;

use super::language_prompt::prompt_initial_language;
use super::message_dialog::{DialogOwner, IssueDialogContent};
use super::runtime_state::MonitorPhase;
use super::single_instance::{Handoff, Startup, StartupLease};
use super::status::StatusIssue;
use super::theme::refresh_visual_settings;
use super::win32::{WindowClass, dispatch_dialog_message, dispatch_message, get_message};
use super::window_position::initial_window_placement;
use super::{AppWindow, main_window_should_be_shown, single_instance, window_proc};
use crate::config::AppConfig;
use crate::i18n::{APP_TITLE, Strings};
use crate::windows_app::com::ComApartment;
use crate::windows_app::module_instance;
use std::env::args_os;
use std::mem::size_of;
use windows::Win32::System::Threading::SetProcessShutdownParameters;
use windows::Win32::UI::Controls::{ICC_WIN95_CLASSES, INITCOMMONCONTROLSEX, InitCommonControlsEx};

pub fn run() -> Result<()> {
    let _com = ComApartment::sta().context("initialize COM apartment")?;
    // Windows 종료 시 대상 앱보다 먼저 음소거를 풀 수 있도록 기본 종료 우선순위(0x280)보다 한 단계 높임
    // 대상 앱이 먼저 끝나 세션에 접근할 수 없으면 음소거가 남을 수 있음
    let _ = unsafe { SetProcessShutdownParameters(0x281, Default::default()) };
    run_window()
}

pub(crate) fn show_startup_error(message: &str) {
    let resources = initialize_resources().ok();
    let owner = startup_dialog_owner(resources.unwrap_or_default());
    let strings = owner.language.strings();
    let content = IssueDialogContent {
        title: APP_TITLE,
        summary: strings.startup_error(),
        explanation: Some(strings.startup_error_explanation()),
        detail: Some(message.into()),
        diagnostic_code: Some("startup-failed"),
        allow_ignore: false,
    };
    if resources.is_some() {
        owner.report(&content);
    } else {
        crate::windows_app::error_message_box(None, APP_TITLE, &content.fallback_body());
    }
}

fn startup_dialog_owner(resources: WindowResources) -> DialogOwner {
    let config = AppConfig::load_existing().unwrap_or_default();
    DialogOwner {
        hwnd: HWND::default(),
        resources,
        language: config.language,
        theme: config.theme,
    }
}

fn show_startup_notice(resources: WindowResources, body: fn(&Strings) -> &str) -> Result<()> {
    let owner = startup_dialog_owner(resources);
    owner.info(APP_TITLE, body(owner.language.strings()))
}

fn run_window() -> Result<()> {
    let names = single_instance::InstanceNames::current();
    let startup = single_instance::acquire(&names)?;
    if matches!(startup, Startup::Handled) {
        return Ok(());
    }

    let resources = initialize_resources()?;
    let _buffers = super::memory_bitmap::PaintBuffers::init();
    let Startup::Ready(mut startup_lease) = startup else {
        return show_startup_notice(resources, Strings::startup_in_progress);
    };
    let handoff_source = startup_lease.replacement_window();
    if single_instance::first_release_running() {
        startup_lease.release_startup_lock();
        return show_startup_notice(resources, Strings::close_older_version);
    }
    if !startup_lease.ready_for_replacement()? {
        startup_lease.release_startup_lock();
        return show_startup_notice(resources, Strings::close_older_dialog);
    }
    let cursor = unsafe { LoadCursorW(None, IDC_ARROW).context("load cursor")? };
    let class_name = PCWSTR(names.main_window.as_ptr());

    let Some(launch) = LaunchConfig::load(handoff_source.is_some(), |config| unsafe {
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

    let start_hidden = launch.start_hidden(args_os().skip(1).any(|arg| arg == "--minimized"));
    let startup_notice_requested = launch.startup_notice_requested();
    let (position, size) = initial_window_placement(&launch.config);
    let mut window = AppWindow::new(
        launch.config,
        resources,
        launch.issues,
        handoff_source,
        launch.origin,
    );
    // 트레이로 시작하면 처음 창을 열 때 목록을 채움. 감시와 복구에는 설정의 등록 목록을 사용
    window.target_list.deferred = start_hidden;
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
    .map_err(|error| match app.borrow_mut().create_error.take() {
        Some(detail) => format!("create main window: {detail}"),
        None => crate::windows_app::error::windows_error("CreateWindowExW (main window)", error),
    })?;

    if !state.start_dispatch() || !complete_handoff(&state, hwnd, &mut startup_lease, resources)? {
        return Ok(());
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

fn complete_handoff(
    state: &window_proc::WindowState,
    hwnd: HWND,
    startup_lease: &mut StartupLease,
    resources: WindowResources,
) -> Result<bool> {
    let app = &state.app;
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
        return Ok(false);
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
                show_startup_notice(resources, Strings::close_older_version)?;
                return Ok(false);
            }
            return other.map(|_| false);
        }
    }
    Ok(true)
}

pub(super) fn run_messages(state: &window_proc::WindowState, hwnd: HWND) -> Result<()> {
    let app = &state.app;
    let mut msg = MSG::default();
    loop {
        state.finish_pending_events();
        match unsafe { get_message(&mut msg) } {
            Ok(true) => {}
            done => {
                // 창이 state의 주소를 보관하므로 state가 해제되기 전에 창을 파괴해야 함
                state.finish_message_loop(hwnd);
                return done.map(|_| ());
            }
        }
        let targets = app.borrow().target_list.hwnd;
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

fn initialize_resources() -> Result<WindowResources> {
    let classes = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_WIN95_CLASSES,
    };
    if !unsafe { InitCommonControlsEx(&classes).as_bool() } {
        return Err(AppError::from("initialize common controls"));
    }
    refresh_visual_settings();
    let instance = module_instance().context("get module handle")?;
    Ok(unsafe { WindowResources::load(instance) })
}

#[cfg(test)]
mod tests {
    use super::super::status::IssueState;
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
