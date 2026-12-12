use super::*;
use crate::config::AppConfig;
use crate::windows_app::module_instance;
use windows::core::w;

unsafe extern "system" fn fixture_proc(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    if message == WM_CREATE {
        let state = unsafe { &*win32::window_data(hwnd).cast::<WindowState>() };
        return LRESULT(if state.app.borrow().create_error.is_some() {
            -1
        } else {
            0
        });
    }
    unsafe { window_proc(hwnd, message, wp, lp) }
}

#[test]
fn startup_cleanup_leaves_the_error_dialog_queue_open_and_running_destruction_quits() {
    let instance = module_instance().unwrap();
    let class = unsafe {
        win32::WindowClass::register(
            w!("UnfocusMute.Test.MainWindowLifetime"),
            Some(fixture_proc),
            win32::WindowResources {
                instance,
                ..Default::default()
            },
            Default::default(),
        )
    };
    let state = || {
        WindowState::new(AppWindow::for_test(
            AppConfig::default(),
            Some(HWND_MESSAGE),
        ))
    };
    let create = |state: &WindowState| unsafe {
        class.create(Some(HWND_MESSAGE), "", WS_CHILD, [0, 0, 1, 1], state)
    };
    let take_quit = || unsafe {
        PeekMessageW(&mut MSG::default(), None, WM_QUIT, WM_QUIT, PM_REMOVE).as_bool()
    };

    let failed = state();
    failed.app.borrow_mut().create_error = Some("control creation failed".into());
    assert!(create(&failed).is_err());
    assert!(!take_quit());

    for discard in [true, false] {
        let window = state();
        let hwnd = create(&window).unwrap();
        assert!(window.start_dispatch());
        // 다른 메시지가 앱 상태를 빌린 도중에 창이 닫히는 상황
        let _busy = window.app.borrow_mut();
        if discard {
            window.destroy_without_quit(hwnd);
        } else {
            unsafe { DestroyWindow(hwnd).unwrap() };
        }
        assert!(window.destroyed() && !window.start_dispatch());
        assert_eq!(take_quit(), !discard);
    }

    for pending_logoff in [false, true] {
        let window = state();
        let hwnd = create(&window).unwrap();
        assert!(window.start_dispatch());
        {
            let mut app = window.app.borrow_mut();
            app.hwnd = hwnd;
            app.runtime.config_reload_timer_ready = true;
            // 로그오프가 확정되면 다른 처리가 앱 상태를 사용 중이어도 음소거부터 해제
            unsafe { win32::send(hwnd, WM_ENDSESSION, usize::from(pending_logoff), 0) };
            assert_eq!(window.live.ending(), pending_logoff);
            assert_eq!(window.pending_end.get(), pending_logoff);
            assert!(app.runtime.config_reload_timer_ready);
        }
        unsafe { PostQuitMessage(0) };
        super::super::bootstrap::run_messages(&window, hwnd).unwrap();
        assert!(window.live.ending() && !window.pending_end.get());
        assert!(!window.app.borrow().runtime.config_reload_timer_ready);
        assert!(window.destroyed() && !take_quit());
    }
}
