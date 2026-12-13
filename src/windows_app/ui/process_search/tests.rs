use super::super::search_picker::PickerSuggestion;
use super::{
    AppWindow, ListCoverage, PROCESS_REFRESH_STALE_INTERVAL, ProcessListSource, ProcessSearch,
    SearchPicker, SearchUpdate, replace_text_if_changed, win32,
};
use crate::i18n::Language;
use crate::windows_app::process::ProcessInfo;
use std::time::Instant;

const NEW_QUERY: SearchUpdate = SearchUpdate::Query { rebuild: true };

fn process((name, pid): (&str, u32)) -> ProcessInfo {
    ProcessInfo {
        name: name.into(),
        pid,
    }
}

fn process_list<'a>(rows: impl IntoIterator<Item = (&'a str, u32)>) -> Vec<ProcessInfo> {
    rows.into_iter().map(process).collect()
}

fn search<'a>(
    by_pid: bool,
    query: &str,
    rows: impl IntoIterator<Item = (&'a str, u32)>,
) -> ProcessSearch {
    let mut search = ProcessSearch {
        by_pid,
        query: query.into(),
        ..Default::default()
    };
    search.list.rows = process_list(rows);
    search.list.coverage = ListCoverage::Complete;
    search
}

fn with_picker(mut search: ProcessSearch) -> (win32::TestWindow, ProcessSearch, String) {
    let (parent, picker) = SearchPicker::message_only();
    search.picker = Some(picker);
    search.last_refresh = Some(Instant::now());
    (parent, search, String::new())
}

fn update(search: &mut ProcessSearch, update: SearchUpdate) {
    search.show_matches(update, Language::En.strings(), true);
}

fn picker(search: &ProcessSearch) -> &SearchPicker {
    search.picker.as_ref().expect("message-only search picker")
}

#[test]
fn audio_notifications_refresh_an_idle_search_after_an_incomplete_read() {
    let (_window, mut search, _) = with_picker(search(false, "", []));
    let edit = picker(&search).edit();
    assert!(search.refresh_on_audio_change(edit));
    scan(&mut search, &[], Err("output unavailable"));
    assert!(!search.retry_due());
    search.last_refresh = Some(Instant::now() - PROCESS_REFRESH_STALE_INTERVAL);
    assert!(search.retry_due());
    scan(&mut search, &[("game.exe", 1)], Ok(true));
    assert!(search.refresh_on_audio_change(edit) && !search.retry_due());
    picker(&search).request_open();
    search.invalidate_audio_sessions();
    assert!(search.refresh_due() && search.closed_picker().is_none());
    assert!(!search.refresh_on_audio_change(edit));
    picker(&search).hide_popup(None);
    assert!(search.refresh_due() && search.closed_picker().is_some());
    search.request = super::RegistrationRequest::Chosen(0);
    assert!(!search.refresh_on_audio_change(edit));
    search.request = super::RegistrationRequest::Input;
    search.source = ProcessListSource::AllProcesses;
    assert!(!search.refresh_on_audio_change(edit));
}

#[test]
fn picker_and_monitor_clear_only_their_own_errors() {
    use super::ProcessRead;
    use super::StatusIssue::{AudioUnavailable, ProcessListUnavailable};
    use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;

    let mut app = AppWindow::for_test(Default::default(), Some(HWND_MESSAGE));
    app.runtime.live.end_session();
    app.finish_process_read(ProcessRead::Requested, Some("session list failed".into()));
    app.release_idle_audio();
    assert_eq!(
        app.issues.detail(ProcessListUnavailable),
        Some("session list failed")
    );

    app.report_issue(AudioUnavailable, Some("monitor unavailable"));
    app.finish_process_read(ProcessRead::Prefetch, None);
    assert!(!app.issues.contains(ProcessListUnavailable));
    assert!(app.issues.contains(AudioUnavailable));
}

fn selected_target(search: &ProcessSearch, text: &mut String) -> Option<(String, Option<u32>)> {
    search
        .target(search.read_input(text)?)
        .map(|(name, pid)| (name.into_owned(), pid))
}

fn pid_for(search: &ProcessSearch, text: &str) -> Option<u32> {
    search.target(text).and_then(|(_, pid)| pid)
}

fn assert_chosen(search: &mut ProcessSearch, row: usize, expected: (&str, Option<u32>)) {
    search.choose_result(row);
    let (name, pid) = search.target("").unwrap();
    assert_eq!((name.as_ref(), pid), expected);
}

#[test]
fn choosing_windows_filenames_preserves_distinct_registrations() {
    let files = [
        (" game.exe", 101),
        ("game.exe", 102),
        ("i\u{307}sim.exe", 103),
        ("İsim.exe", 104),
    ];
    for by_pid in [false, true] {
        let mut search = search(by_pid, "", files);
        let mut config = crate::config::AppConfig::default();
        refilter(&mut search, Language::En);
        for (row, (name, pid)) in files.into_iter().enumerate() {
            search.choose_result(row);
            let (chosen, selected_pid) = search.target("").unwrap();
            assert!(config.add_normalized_target(chosen.as_ref().into(), selected_pid));
            assert!(config.contains_normalized_target((name, by_pid.then_some(pid))));
        }
    }
}

fn refilter(search: &mut ProcessSearch, language: Language) {
    search.show_matches(SearchUpdate::RefreshChoices, language.strings(), true);
}

fn scan(
    search: &mut ProcessSearch,
    rows: &[(&str, u32)],
    coverage: Result<bool, &'static str>,
) -> bool {
    let (changed, _) = search.list.refresh(|next| {
        next.extend(rows.iter().copied().map(process));
        coverage.map_err(Into::into)
    });
    refilter(search, Language::En);
    changed
}

#[test]
fn caret_keys_edit_text_without_committing_the_highlighted_row() {
    use windows::Win32::UI::Controls::{EM_GETSEL, EM_SETSEL};
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        VIRTUAL_KEY, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_RIGHT, VK_SPACE,
    };
    use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;

    for (by_pid, query) in [(false, ""), (false, "game"), (true, ""), (true, "game")] {
        let second_name = if by_pid { "game.exe" } else { "game2.exe" };
        let rows = [("game.exe", 101), (second_name, 202)];
        let (_parent, search, mut text) = with_picker(search(by_pid, query, rows));
        win32::reset_test_keyboard();
        let edit = picker(&search).edit();
        let mut app = AppWindow::for_test(Default::default(), None);
        app.search = search;
        app.search.show_matches(NEW_QUERY, app.strings, true);
        let press = |app: &mut AppWindow, key: VIRTUAL_KEY| {
            let msg = win32::test_message(edit, WM_KEYDOWN, key.0.into(), 0);
            app.handle_pretranslated_message(&msg)
        };
        assert!(picker(&app.search).move_selection(VK_DOWN));
        assert!(press(&mut app, VK_SPACE));
        let text_len = win32::window_text_len(edit);
        for (caret_key, next_caret) in [
            (VK_LEFT, 3),
            (VK_RIGHT, 5),
            (VK_HOME, 0),
            (VK_END, text_len),
        ] {
            unsafe { win32::send(edit, EM_SETSEL, 4, 4) };
            let results = picker(&app.search);
            assert!(results.move_selection(VK_DOWN));
            if matches!(caret_key, VK_LEFT | VK_RIGHT) {
                assert!(!press(&mut app, caret_key));
            } else {
                // Home과 End는 목록에서도 쓰므로 입력란에 직접 보내 커서 이동 확인
                assert!(results.handles_row_key(caret_key, edit));
            }
            unsafe { win32::send(edit, WM_KEYDOWN, usize::from(caret_key.0), 1) };
            let caret = unsafe { win32::send(edit, EM_GETSEL, 0, 0) };
            assert_eq!(usize::from(win32::loword(caret.0 as u32)), next_caret);
            let results = picker(&app.search);
            assert!(results.open_or_pending());
            assert!(!results.handles_row_key(VK_HOME, edit));
            assert!(!results.handles_row_key(VK_END, edit));
            assert_eq!(results.suggestion(edit), Some(PickerSuggestion::Row(1)));
            assert_eq!(app.search.request.row(), Some(0));
            let input = app.search.read_input(&mut text).unwrap();
            assert_eq!(pid_for(&app.search, input), by_pid.then_some(101));
            assert!(text.is_empty());
            results.assert_edit_text(if by_pid {
                "game.exe (PID 101)"
            } else {
                "game.exe"
            });

            assert!(!press(&mut app, VK_SPACE));
            assert!(press(&mut app, VK_ESCAPE));
            let results = picker(&app.search);
            assert!(!results.open_or_pending());
            assert_eq!(results.selected_result_index(), Some(0));
            assert_eq!(results.suggestion(edit), None);
        }
    }
}

#[test]
fn tab_accepts_the_highlighted_candidate_then_allows_focus_to_move() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_DOWN, VK_TAB};
    use windows::Win32::UI::WindowsAndMessaging::WM_KEYDOWN;

    for by_pid in [false, true] {
        let name = "steam.exe";
        let (_parent, search, mut text) = with_picker(search(by_pid, "st", [(name, 101)]));
        win32::reset_test_keyboard();
        let edit = picker(&search).edit();
        let mut app = AppWindow::for_test(Default::default(), None);
        app.search = search;
        app.search.show_matches(NEW_QUERY, app.strings, true);
        assert!(picker(&app.search).move_selection(VK_DOWN));
        let tab = win32::test_message(edit, WM_KEYDOWN, VK_TAB.0.into(), 0);
        assert!(app.handle_pretranslated_message(&tab));
        assert!(!picker(&app.search).open_or_pending());
        assert_eq!(
            selected_target(&app.search, &mut text),
            Some((name.into(), by_pid.then_some(101)))
        );
        let held_tab = win32::test_message(edit, WM_KEYDOWN, VK_TAB.0.into(), 1 << 30);
        assert!(app.handle_pretranslated_message(&held_tab));
        assert!(!app.handle_pretranslated_message(&tab));
        assert!(app.config.targets.is_empty());
    }
}

#[test]
fn changing_mode_keeps_the_chosen_app_as_its_pids_change() {
    let rows = |pids: &[u32]| {
        std::iter::once(("game-helper.exe", 202))
            .chain(pids.iter().map(|&pid| ("game.exe", pid)))
            .chain([("game.exe.bin", 404)])
            .collect::<Vec<_>>()
    };
    let (_parent, mut search, mut text) = with_picker(search(false, "game", rows(&[101])));
    let refresh = |search: &mut ProcessSearch, event, pids, replacement| {
        search.list.rows = process_list(rows(pids).into_iter().chain(replacement));
        update(search, event);
    };
    update(&mut search, NEW_QUERY);
    search.choose_result(1);
    search.by_pid = true;
    for (event, pids) in [
        (SearchUpdate::ChangeMode, &[][..]),
        (SearchUpdate::RefreshChoices, &[101]),
        (SearchUpdate::RefreshChoices, &[101, 303]),
    ] {
        refresh(&mut search, event, pids, None);
        let shown = search.rows.matching().map(|choice| choice.pid.unwrap());
        assert!(shown.eq(pids.iter().copied()));
        assert_eq!(search.request.row(), None);
        picker(&search).assert_edit_text("game.exe");
        let target = search.refreshed_pid_target("");
        assert_eq!(
            target.as_ref().map(|(name, pid)| (name.as_ref(), *pid)),
            match pids {
                [pid] => Some(("game.exe", Some(*pid))),
                _ => None,
            }
        );
    }
    search.choose_result(1);
    search.list.coverage = ListCoverage::Partial;
    let target = |search: &ProcessSearch, text: &mut String| {
        let input = search.read_input(text).unwrap();
        search.refreshed_pid_target(input).and_then(|(_, pid)| pid)
    };
    assert_eq!(target(&search, &mut text), Some(303));
    for (pids, replacement, expected) in [
        (&[101, 202, 303][..], None, Some(303)),
        (&[101][..], Some(("replacement.exe", 303)), None),
    ] {
        refresh(&mut search, SearchUpdate::RefreshChoices, pids, replacement);
        assert_eq!(target(&search, &mut text), expected);
    }

    search.by_pid = false;
    update(&mut search, SearchUpdate::ChangeMode);
    assert_eq!(
        selected_target(&search, &mut text),
        Some(("game.exe".into(), None))
    );
}

#[test]
fn registering_a_chosen_filename_after_exit_keeps_the_original_target() {
    use crate::config::AppConfig;

    let rows = [("game-helper.exe", 202), ("game.exe", 101)];
    let (_parent, mut search, mut text) = with_picker(search(false, "game", rows));
    update(&mut search, NEW_QUERY);
    search.choose_result(1);
    search.list.rows.retain(|p| p.pid != 101);
    update(&mut search, SearchUpdate::RefreshChoices);

    assert_eq!(search.request.row(), None);
    picker(&search).assert_edit_text("game.exe");
    let (name, pid) = search.target("").unwrap();
    let mut config = AppConfig::default();
    assert!(config.add_normalized_target(name.as_ref().into(), pid));
    assert!(config.contains_normalized_target(("game.exe", None)));
    assert!(!config.contains_normalized_target(("game-helper.exe", None)));

    search.choose_result(0);
    assert_eq!(
        selected_target(&search, &mut text),
        Some(("game-helper.exe".into(), None))
    );
}

#[test]
fn changing_language_updates_grouped_search_labels_and_keeps_the_filename() {
    let mut search = search(false, "processes", [101, 202].map(|pid| ("game.exe", pid)));
    refilter(&mut search, Language::En);
    assert!(search.rows.matching().eq([search.rows.choice(0)]));
    assert_eq!(search.rows.choice(0).label, "game.exe (2 processes)");

    refilter(&mut search, Language::Ko);
    assert!(search.rows.is_empty());
    search.query = "프로세스 2개".into();
    search.show_matches(
        SearchUpdate::Query { rebuild: false },
        Language::Ko.strings(),
        true,
    );
    assert_eq!(search.rows.choice(0).label, "game.exe (프로세스 2개)");
    assert_chosen(&mut search, 0, ("game.exe", None));
}

#[test]
fn typing_reports_only_changes_to_the_visible_rows() {
    let processes = [
        ("game-a.exe", 1),
        ("game-b.exe", 2),
        ("paint.exe", 3),
        ("z-game.exe", 4),
    ];
    let mut search = search(false, "", processes);
    search.rebuild_choices(Language::En.strings());
    for (query, start, rows) in [
        ("ga", Some(0), &[0, 1, 3][..]),
        ("game", None, &[0, 1, 3][..]),
        ("game-b", Some(0), &[1][..]),
        ("exe", Some(0), &[0, 1, 2, 3][..]),
        ("", None, &[0, 1, 2, 3][..]),
        ("game", Some(2), &[0, 1, 3][..]),
        ("game-a", Some(1), &[0][..]),
        ("missing", Some(0), &[][..]),
        ("absent", None, &[][..]),
    ] {
        search.query = query.into();
        assert_eq!(search.rows.filter(query, false).map(|c| c.first), start);
        assert!(
            search
                .rows
                .matching()
                .eq(rows.iter().map(|&i| search.rows.choice(i)))
        );
    }
}

#[test]
fn numeric_pid_input_and_explicit_filename_choices_remain_distinct() {
    let (_parent, mut search, mut text) = with_picker(search(false, "", []));
    for (query, expected) in [
        ("123", Some(123)),
        ("١٢٣", Some(123)),
        ("۱۲۳", Some(123)),
        ("१२३", Some(123)),
        ("１２３", Some(123)),
        ("٠٠١٢٣", Some(123)),
        ("١٢٤", None),
        ("０", None),
        ("４２９４９６７２９６", None),
        ("-123", None),
    ] {
        let filename = format!("{query}-tool.exe");
        search.by_pid = true;
        search.query = query.into();
        search.list.rows = process_list([(filename.as_str(), 456), ("player.exe", 123)]);
        search.list.rows.sort_by(|a, b| a.name.cmp(&b.name));
        update(&mut search, NEW_QUERY);
        let input = search.read_input(&mut text).unwrap();
        assert_eq!(input, query);
        assert_eq!(pid_for(&search, input), expected, "{query}");
        let row = search
            .rows
            .matching()
            .position(|choice| choice.name == filename)
            .unwrap();
        assert_chosen(&mut search, row, (filename.as_str(), Some(456)));

        search.by_pid = false;
        update(&mut search, SearchUpdate::ChangeMode);
        assert_chosen(&mut search, 0, (filename.as_str(), None));
    }
}

#[test]
fn pid_registration_rechecks_the_original_input_before_adding_the_target() {
    use crate::config::AppConfig;

    const GAME: (&str, u32) = ("game.exe", 3408);
    const SIBLING: (&str, u32) = ("game.exe", 13408);
    const REUSED: (&str, u32) = ("game-helper.exe", 3408);
    const LONGER_NAME: (&str, u32) = ("game.exe.bin", 9104);
    for (query, before, after, complete, expected) in [
        ("3408", &[GAME][..], &[GAME, SIBLING][..], true, Some(GAME)),
        ("3408", &[GAME], &[SIBLING], true, None),
        ("3408", &[SIBLING], &[GAME], true, None),
        ("3408", &[GAME], &[REUSED], true, None),
        ("3408", &[GAME], &[GAME, SIBLING], false, Some(GAME)),
        ("３４０８", &[GAME], &[GAME], false, Some(GAME)),
        ("3408", &[GAME], &[REUSED], false, None),
        ("3408", &[GAME], &[SIBLING], false, None),
        ("3408", &[SIBLING], &[GAME], false, None),
        ("game.exe", &[GAME], &[GAME], false, None),
        ("game", &[GAME], &[GAME], false, None),
        ("game.exe", &[GAME], &[SIBLING], true, Some(SIBLING)),
        ("game.exe", &[GAME], &[LONGER_NAME], true, None),
        ("game", &[GAME], &[REUSED], true, None),
        ("game", &[GAME], &[GAME, SIBLING], true, None),
        ("game", &[GAME], &[], true, None),
    ] {
        let mut search = search(true, query, []);
        scan(&mut search, before, Ok(true));
        search.remember_pid_candidate(query);
        scan(&mut search, after, Ok(complete));
        let mut config = AppConfig::default();
        if let Some((name, pid)) = search.refreshed_pid_target(query) {
            assert!(config.add_normalized_target(name.as_ref().into(), pid));
        }
        let stored = config
            .targets
            .first()
            .map(|t| (t.name.as_ref(), t.pid.unwrap()));
        assert_eq!(
            stored, expected,
            "{query} {before:?} -> {after:?} (complete={complete})"
        );
    }
}

#[test]
fn pid_registration_accepts_a_unique_full_name_or_an_explicit_choice() {
    let mut search = search(true, "game", [("game.exe", 101)]);
    refilter(&mut search, Language::En);
    search.choose_result(1);
    assert_eq!(search.request.row(), None);
    assert_eq!(pid_for(&search, "game"), None);
    assert_eq!(pid_for(&search, "GAME.EXE"), Some(101));
    assert_chosen(&mut search, 0, ("game.exe", Some(101)));
    search.list.rows.push(process(("game.exe", 202)));
    update(&mut search, NEW_QUERY);
    assert!(search.target("game.exe").is_none());
    for (query, pid) in [("game", 101), ("20", 202)] {
        search.query = query.into();
        update(&mut search, NEW_QUERY);
        assert!(search.target(query).is_none());
        assert_chosen(&mut search, 0, ("game.exe", Some(pid)));
    }
}

#[test]
fn losing_an_explicit_pid_choice_blocks_both_name_and_prefix_inference() {
    let mut search = search(true, "play", [("player.exe", 101)]);
    refilter(&mut search, Language::En);
    assert_chosen(&mut search, 0, ("player.exe", Some(101)));
    let unavailable = Err("audio unavailable");
    assert!(scan(&mut search, &[], unavailable));
    assert_eq!(pid_for(&search, "player.exe"), None);
    assert!(!scan(&mut search, &[], unavailable));

    for next in [[("player.exe", 101)], [("player-launcher.exe", 404)]] {
        scan(&mut search, &next, Ok(true));
        assert!(search.target(next[0].0).is_none());
    }
    assert_chosen(&mut search, 0, ("player-launcher.exe", Some(404)));
}

#[test]
fn filename_registration_uses_only_the_text_or_a_confirmed_choice() {
    use windows::Win32::UI::Input::KeyboardAndMouse::VK_DOWN;

    let (_parent, mut search, mut text) = with_picker(search(false, "", [("game.bin.exe", 101)]));
    let mut target_name =
        |search: &ProcessSearch| selected_target(search, &mut text).map(|(name, _)| name);
    for (query, literal) in [("game.bin", Some("game.bin")), ("game", None)] {
        search.query = query.into();
        update(&mut search, NEW_QUERY);
        assert_eq!(target_name(&search).as_deref(), literal);
        assert!(picker(&search).move_selection(VK_DOWN));
        assert_eq!(target_name(&search).as_deref(), literal);
        win32::set_text(picker(&search).edit(), "arrived-before-en-change.bin");
        assert_eq!(
            target_name(&search).as_deref(),
            Some("arrived-before-en-change.bin")
        );
        search.choose_result(0);
        assert_eq!(target_name(&search).as_deref(), Some("game.bin.exe"));
    }
}

#[test]
fn search_cache_expires_on_timeout_or_an_audio_change_in_audio_mode() {
    let mut search = ProcessSearch::default();
    let now = Instant::now();
    assert!(search.refresh_due());
    search.last_refresh = Some(now);
    assert!(!search.refresh_due());
    search.invalidate_audio_sessions();
    assert_eq!(search.last_refresh, None);
    search.source = ProcessListSource::AllProcesses;
    search.last_refresh = Some(now);
    search.invalidate_audio_sessions();
    assert_eq!(search.last_refresh, Some(now));
    search.last_refresh = Some(now - PROCESS_REFRESH_STALE_INTERVAL);
    assert!(search.refresh_due());
}

#[test]
fn text_updates_reuse_and_clear_the_scratch_buffer() {
    let mut current = String::from("game.exe");
    let mut next = String::new();
    for (text, changed) in [("game.exe", false), ("chat.exe", true)] {
        next.push_str(text);
        assert_eq!(replace_text_if_changed(&mut current, &mut next), changed);
        assert_eq!(current, text);
        assert!(next.is_empty());
    }
}
