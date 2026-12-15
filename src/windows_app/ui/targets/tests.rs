use super::super::window_proc::WindowState;
use super::*;
use crate::config::AppConfig;
use windows::Win32::UI::WindowsAndMessaging::WM_LBUTTONUP;

pub(in super::super) struct TestList {
    // 목록이 state의 주소를 참조하므로 부모 창을 먼저 파괴
    pub window: win32::TestWindow,
    pub state: Box<WindowState>,
    pub list: HWND,
}

impl TestList {
    pub fn games(count: usize) -> AppConfig {
        let mut config = AppConfig::default();
        for i in 0..count {
            config.add_target(format!("game{i:02}.exe"));
        }
        config
    }

    pub(in super::super) fn new(
        window: win32::TestWindow,
        config: AppConfig,
        size: [i32; 2],
    ) -> Self {
        // 실제 오디오와 시작 프로그램 설정에 접근하지 않도록 인계 대기 상태로 생성
        let state = Box::new(WindowState::new(AppWindow::for_test(
            config,
            Some(HWND::default()),
        )));
        let [width, height] = size;
        let list = unsafe {
            window
                .controls
                .target_list(&*state, [0, 0, width, height])
                .unwrap()
        };
        {
            let mut app = state.app.borrow_mut();
            app.hwnd = window.controls.hwnd;
            app.target_list.hwnd = list;
            app.rebuild_target_list();
        }
        Self {
            window,
            state,
            list,
        }
    }

    pub(in super::super) fn hidden(config: AppConfig, size: [i32; 2]) -> Self {
        Self::new(win32::TestWindow::hidden([0; 4]), config, size)
    }
    pub fn rect(&self, row: usize) -> RECT {
        list_item_rect(self.list, row).unwrap()
    }

    pub fn send(&self, message: u32, wparam: usize, lparam: isize) -> LRESULT {
        unsafe { win32::send(self.list, message, wparam, lparam) }
    }

    pub fn click(&self, row: usize, message: u32, flags: usize) -> POINT {
        use super::super::geometry::{point, point_lparam};
        let r = self.rect(row);
        let at = point(4, (r.top + r.bottom) / 2);
        self.send(message, flags, point_lparam(at).0);
        at
    }

    fn left_click(&self, row: usize, modifiers: usize) {
        self.click(row, WM_LBUTTONDOWN, modifiers | 1);
        self.click(row, WM_LBUTTONUP, modifiers);
    }

    pub fn wheel(&self, delta: i16) {
        self.send(WM_MOUSEWHEEL, usize::from(delta as u16) << 16, 0);
    }
}

#[test]
fn removing_the_top_rows_keeps_the_next_app_in_display_order() {
    let mut config = AppConfig::default();
    for i in 0..16 {
        config.add_target(format!("app{i:02}.exe"));
    }
    config.move_target_row(15, 8).unwrap();
    let fixture = TestList::hidden(config, [280, 150]);
    let mut app = fixture.state.app.borrow_mut();
    set_top_row(fixture.list, 6);
    for index in [7, 6, 1] {
        assert!(app.config.remove_target_at(index));
    }
    app.rebuild_target_list();
    assert_eq!(top_row(fixture.list), 5);
    let first = &app.target_list.rows[5];
    assert_eq!(app.config.targets[first.index].name.as_ref(), "app15.exe");
}

#[test]
fn first_display_uses_the_latest_registrations_and_preserves_selection_afterwards() {
    let fixture = TestList::hidden(AppConfig::default(), [240, 160]);
    let mut app = fixture.state.app.borrow_mut();
    app.target_list.deferred = true;
    app.config = crate::fixtures::config(&["a.exe", "b.exe"]);
    app.refresh_targets();
    assert!(!app.runtime.rules.is_empty());
    assert_eq!(NativeItems::List(fixture.list).count(), 0);

    app.config.remove_target_at(0);
    app.config.set_target_note_at(0, "memo");
    app.refresh_targets();
    assert!(app.target_list.rows.is_empty());
    app.prepare_first_display();
    assert_eq!(NativeItems::List(fixture.list).count(), 1);
    assert_eq!(fixture.rect(0).bottom, px(TARGET_PLAIN_ROW_HEIGHT));
    selection::select_only(fixture.list, Some(0));
    app.prepare_first_display();
    assert_eq!(app.selected_target().unwrap().identity(), ("b.exe", None));
}

fn selection_list() -> TestList {
    let config = crate::fixtures::config(&[
        "a.exe", "b.exe", "c.exe", "d.exe", "e.exe", "f.exe", "g.exe",
    ]);
    TestList::hidden(config, [180, 320])
}

#[test]
fn shift_click_keeps_the_anchor_and_ctrl_adds_to_the_selection() {
    use super::super::runtime_state::MonitorPhase;

    let fixture = selection_list();
    fixture.state.app.borrow_mut().runtime.phase = MonitorPhase::Active;
    let list = fixture.list;
    for (flags, row, anchor, expected) in [
        (MK_SHIFT, 2, 2, &[2][..]),
        (MK_SHIFT, 4, 2, &[2, 3, 4]),
        (MK_SHIFT, 0, 2, &[0, 1, 2]),
        (MK_SHIFT, 2, 2, &[2]),
        (MK_CONTROL, 5, 5, &[2, 5]),
        (MK_CONTROL | MK_SHIFT, 3, 5, &[2, 3, 4, 5]),
        (MK_SHIFT, 4, 5, &[4, 5]),
    ] {
        fixture.click(row, WM_LBUTTONDOWN, flags | 1);
        assert!(fixture.state.app.borrow().target_list.drag.is_none());
        fixture.click(row, WM_LBUTTONUP, flags);
        assert!(selection::selected_rows(list).eq(expected.iter().copied()));
        assert_eq!(selection::caret(list), Some(row));
        assert_eq!(selection::anchor(list), Some(anchor));
    }
}

#[test]
fn shift_click_uses_the_nearest_remaining_selection() {
    let fixture = selection_list();
    for (ctrl_clicks, row, modifiers, expected) in [
        (&[1, 4, 4][..], 3, MK_SHIFT, &[1, 2, 3][..]),
        (&[1, 5, 3, 3], 2, MK_SHIFT, &[1, 2]),
        (&[1, 5, 3, 3], 4, MK_CONTROL | MK_SHIFT, &[1, 4, 5]),
        (&[1, 5, 3, 3], 3, MK_SHIFT, &[1, 2, 3]),
        (&[4, 4], 3, MK_SHIFT, &[3]),
    ] {
        selection::select_only(fixture.list, None);
        for &row in ctrl_clicks {
            fixture.left_click(row, MK_CONTROL);
        }
        fixture.left_click(row, modifiers);
        assert_eq!(
            selection::selected_rows(fixture.list).collect::<Vec<_>>(),
            expected,
            "Ctrl clicks {ctrl_clicks:?}, then row {row}"
        );
    }
}

#[test]
fn arrows_start_from_the_selection_nearest_the_last_click() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_UP};
    let fixture = selection_list();
    win32::reset_test_keyboard();
    let (state, list) = (&fixture.state, fixture.list);
    for (clicks, arrow, expected) in [
        (&[5, 1][..], VK_DOWN, 2),
        (&[1, 4, 4], VK_DOWN, 2),
        (&[5, 0, 4, 4], VK_UP, 4),
        (&[5, 1, 3, 3], VK_UP, 0),
        (&[5, 1, 3, 3], VK_DOWN, 6),
    ] {
        selection::select_only(list, None);
        for &row in clicks {
            fixture.left_click(row, MK_CONTROL);
        }
        state.app.borrow_mut().rebuild_target_list();
        fixture.send(WM_KEYDOWN, arrow.0 as usize, 0);
        assert_eq!(
            selection::selected_rows(list).collect::<Vec<_>>(),
            [expected],
            "clicks={clicks:?}, arrow={arrow:?}"
        );
    }
    for row in 2..=4 {
        selection::mark(list, row, true);
    }
    selection::move_caret(list, 4);
    selection::set_anchor(list, 2);
    state.app.borrow_mut().rebuild_target_list();
    assert_eq!(
        (selection::anchor(list), selection::caret(list)),
        (Some(2), Some(4))
    );
}

#[test]
fn deleting_the_caret_row_keeps_the_shift_anchor_and_updates_accessible_rows() {
    use windows::Win32::System::Variant::VARIANT;
    let _com = crate::windows_app::com::ComApartment::sta().unwrap();
    let fixture = selection_list();
    let list = fixture.list;
    let mut app = fixture.state.app.borrow_mut();
    let strings = app.strings;
    let status = |i: i32| {
        let child = VARIANT::from(i + 1);
        unsafe { win32::accessible(list).get_accDescription(&child) }
            .unwrap()
            .to_string()
    };
    assert!(app.config.set_target_enabled_at(4, false));
    app.rebuild_target_list();
    assert_eq!(status(3), strings.target_ready());
    assert_eq!(status(4), strings.target_excluded());

    selection::select_only(list, Some(3));
    assert!(app.config.remove_target_at(3));
    app.rebuild_target_list();
    assert_eq!(selection::anchor(list), Some(3));
    assert_eq!(selection::caret(list), Some(0));
    assert_eq!(selection::count(list), 0);
    assert_eq!(status(3), strings.target_excluded());
    assert_eq!(status(4), strings.target_ready());
    app.target_list.clear_descriptions(0..6);
}

#[test]
fn moving_focus_to_another_control_clears_the_row_highlight() {
    use windows::Win32::UI::WindowsAndMessaging::WS_TABSTOP;

    let config = crate::fixtures::config(&["first.exe", "second.exe"]);
    let fixture = TestList::hidden(config, [90, 60]);
    let list = fixture.list;
    let button = fixture
        .window
        .controls
        .create(win32::BUTTON, "", WS_TABSTOP, [0; 4], 2)
        .unwrap();
    selection::select_only(list, Some(1));
    fixture.send(WM_KILLFOCUS, button.0 as usize, 0);
    assert!(selection::count(list) == 0);
    fixture.send(WM_SETFOCUS, button.0 as usize, 0);
    assert_eq!(selection::selected_rows(list).collect::<Vec<_>>(), [1]);
    selection::mark(list, 0, true);
    assert_eq!(selection::single_selected_row(list), None);
    selection::mark(list, 1, false);
    selection::move_caret(list, 1);
    assert_eq!(selection::single_selected_row(list), Some(0));
}

#[test]
fn ctrl_click_context_commands_change_only_the_selected_registrations() {
    use super::super::{constants::*, geometry::point_lparam, search_picker::SearchPicker};
    use crate::config::AppConfig;
    use crate::fixtures::{TestDir, config};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::WindowsAndMessaging::{
        EN_KILLFOCUS, EN_UPDATE, WM_RBUTTONDOWN, WM_RBUTTONUP,
    };

    // 설정 경로가 프로세스에 캐시되므로 임시 APPDATA를 지정한 자식 프로세스에서 저장 검증
    const CHILD: &str = "UNFOCUSMUTE_SELECTION_TEST_DIR";
    let Some(dir) = std::env::var_os(CHILD) else {
        let dir = TestDir::new();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "windows_app::ui::targets::tests::ctrl_click_context_commands_change_only_the_selected_registrations", "--nocapture"])
            .env(CHILD, dir.path()).env("APPDATA", dir.path()).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let bytes = std::fs::read(dir.path().join("UnfocusMute/config.json"))
            .expect("child test must write the final settings");
        let saved = AppConfig::from_file_bytes(&bytes).unwrap();
        let remaining: Vec<_> = saved
            .target_display_order()
            .into_iter()
            .map(|i| saved.targets[i].identity())
            .collect();
        assert_eq!(remaining, [("b.exe", None), ("a.exe", Some(42))]);
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    assert_eq!(dir.parent(), Some(std::env::temp_dir().as_path()));
    assert_eq!(
        Some(dir.as_os_str()),
        std::env::var_os("APPDATA").as_deref()
    );
    assert!(
        dir.file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("unfocusmute-test-")
    );
    let mut config = config(&["a.exe", "b.exe"]);
    config.add_pid_target("a.exe", 42);
    config.set_target_note_at(0, "first");
    config.set_target_enabled_at(0, false);
    config.move_target_row(2, 0);
    config.save_first_run().unwrap();
    let (parent, picker) = SearchPicker::message_only();
    let edit = picker.edit();
    let fixture = TestList::new(parent, config, [180, 120]);
    let (state, list) = (&fixture.state, fixture.list);
    {
        let mut app = state.app.borrow_mut();
        app.search.register_button =
            fixture
                .window
                .child(win32::BUTTON, Default::default(), [0; 4]);
        win32::set_text(edit, "c.exe");
        app.search.picker = Some(picker);
        app.add_process_picker_target();
        assert!(selection::selected(list, 3));
        assert_eq!(
            fixture.rect(3).bottom,
            win32::client_rect(list).unwrap().bottom
        );
    }
    let ctrl = |row| fixture.left_click(row, MK_CONTROL);
    let notify_search = |notification| {
        state.app.borrow_mut().command(win32::Command {
            id: ID_RUNNING,
            notification,
            source: edit,
        });
    };
    unsafe { win32::send(edit, WM_KILLFOCUS, list.0 as usize, 0) };
    notify_search(EN_KILLFOCUS as u16);
    ctrl(1);
    assert_eq!(selection::selected_rows(list).collect::<Vec<_>>(), [1, 3]);
    let mut pos = fixture.click(1, WM_RBUTTONDOWN, 2);
    fixture.click(1, WM_RBUTTONUP, 0);
    assert_eq!(selection::selected_rows(list).collect::<Vec<_>>(), [1, 3]);
    assert!(unsafe { ClientToScreen(list, &mut pos) }.as_bool());
    let apply = |position, command| {
        let mut app = state.app.borrow_mut();
        app.prepare_target_context_menu(position)
            .unwrap()
            .apply(&mut app, command)
    };
    apply(point_lparam(pos), ID_TARGET_CONTEXT_TOGGLE_ENABLED);
    assert_eq!(selection::selected_rows(list).collect::<Vec<_>>(), [1, 3]);
    let saved_targets = || AppConfig::load_existing().unwrap().targets;
    let flags = || {
        saved_targets()
            .iter()
            .map(|t| t.enabled)
            .collect::<Vec<_>>()
    };
    assert_eq!(flags(), [false, true, true, false]);
    let keyboard = LPARAM(-1);
    apply(keyboard, ID_TARGET_CONTEXT_TOGGLE_ENABLED);
    assert_eq!(flags(), [true, true, true, true]);
    let note = apply(keyboard, ID_TARGET_CONTEXT_EDIT_NOTE).unwrap();
    {
        let mut app = state.app.borrow_mut();
        assert!(app.save_target_note(&note, " shared  "));
        let notes = &app.config.targets;
        assert!(std::rc::Rc::ptr_eq(
            notes[0].note.as_ref().unwrap(),
            notes[3].note.as_ref().unwrap()
        ));
    }
    let saved = saved_targets();
    let notes: Vec<_> = saved.iter().map(|t| t.note.as_deref()).collect();
    assert_eq!(notes, [Some("shared"), None, None, Some("shared")]);
    apply(keyboard, ID_REMOVE);
    ctrl(0);
    assert_eq!(selection::selected_rows(list).collect::<Vec<_>>(), [0, 1]);
    ctrl(0);
    fixture.click(0, WM_RBUTTONDOWN, 2);
    assert_eq!(selection::selected_rows(list).collect::<Vec<_>>(), [0]);
    notify_search(EN_UPDATE as u16);
    assert_eq!(selection::count(list), 0);
}
