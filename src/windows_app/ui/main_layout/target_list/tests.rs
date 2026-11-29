use super::*;
use crate::windows_app::ui::{
    geometry::{edges, move_pixels, point, point_lparam},
    memory_bitmap::MemoryBitmap,
    target_model::TARGET_NOTE_ROW_HEIGHT,
    target_scroll, targets,
    targets::tests::TestList,
};
use windows::Win32::Graphics::Gdi::{GetUpdateRect, ValidateRect};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_END, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{
    LB_GETITEMHEIGHT, LB_SETSEL, SB_BOTTOM, SB_ENDSCROLL, SB_LINEUP, WM_KEYDOWN, WM_LBUTTONDOWN,
    WM_PRINTCLIENT, WM_VSCROLL,
};

#[test]
fn registering_more_apps_preserves_native_row_heights() {
    let fixture = TestList::hidden(Default::default(), [180, 137]);
    let (state, list) = (&fixture.state, fixture.list);
    let send = |message, wparam| fixture.send(message, wparam, 0);
    for count in 1..=10 {
        let mut app = state.app.borrow_mut();
        app.config.add_target(format!("game{count:02}.exe"));
        if count % 2 == 0 {
            app.config.set_target_note_at(count - 1, "note");
        }
        app.rebuild_target_list();
        for row in 0..count {
            let expected = [TARGET_PLAIN_ROW_HEIGHT, TARGET_NOTE_ROW_HEIGHT][row % 2];
            let actual = send(LB_GETITEMHEIGHT, row).0;
            assert_eq!(actual, px(expected) as isize, "count={count}, row={row}");
        }
    }
    let wheel_scrolls = target_scroll::wheel_lines() != 0;
    send(WM_VSCROLL, SB_BOTTOM.0 as usize);
    let last = fixture.rect(9);
    assert_eq!(last.bottom, win32::client_rect(list).unwrap().bottom);
    let check_wheel_limit = |row, direction: i16| {
        let before = fixture.rect(row);
        let top = targets::top_row(list);
        unsafe { assert!(ValidateRect(Some(list), None).as_bool()) };
        for delta in [120, 30, 120] {
            fixture.wheel(direction * delta);
            assert_eq!(fixture.rect(row), before);
            assert!(!unsafe { GetUpdateRect(list, None, false) }.as_bool());
        }
        fixture.wheel(-direction * 120);
        assert_eq!(targets::top_row(list) != top, wheel_scrolls);
        targets::set_top_row(list, top as usize);
    };
    check_wheel_limit(9, -1);
    let first_full = targets::top_row(list) as usize;
    let clipped = fixture.rect(first_full - 1);
    assert!(clipped.top < 0 && clipped.bottom > 0);
    fixture.send(LB_SETSEL, 1, (first_full - 1) as isize);
    send(WM_VSCROLL, SB_BOTTOM.0 as usize);
    fixture.send(WM_LBUTTONDOWN, 9, point_lparam(point(4, 1)).0);
    assert!(!targets::selection::selected(list, first_full - 1));
    assert_eq!(fixture.rect(first_full - 1), clipped);
    let (hit, _) =
        targets::target_list_row_at_client_point(list, point(4, clipped.bottom - 1)).unwrap();
    assert_eq!(hit, first_full - 1);
    let bitmap = MemoryBitmap::for_test(last.right, last.bottom);
    let palette = state.app.borrow().theme.palette;
    let selected = palette
        .contrast_row(true, false)
        .map_or(palette.selected_row, |(bg, _)| bg);
    let select = |row| targets::selection::select_only(list, Some(row));
    select(9);
    send(WM_PRINTCLIENT, bitmap.dc().0 as usize);
    let row = fixture.rect(9);
    assert_eq!(
        bitmap.pixel_at(px(10), (row.top + row.bottom) / 2),
        selected
    );
    if palette.contrast_row(false, false).is_none() {
        assert_eq!(
            bitmap.pixel_at(last.right / 2, clipped.bottom - 1),
            palette.border
        );
    }
    targets::set_top_row(list, 0);
    assert_eq!(fixture.rect(0).top, 0);
    check_wheel_limit(0, 1);
    select(6);
    assert_eq!(fixture.rect(6).bottom, last.bottom);
    fixture.send(LB_SETSEL, 1, 5);
    state.app.borrow_mut().rebuild_target_list();
    assert!(targets::selection::selected(list, 5) && targets::selection::selected(list, 6));
    assert_eq!(fixture.rect(6).bottom, last.bottom);
    send(WM_KEYDOWN, VK_SHIFT.0 as usize);
    send(WM_VSCROLL, SB_ENDSCROLL.0 as usize);
    assert_eq!(fixture.rect(6).bottom, last.bottom);
    {
        let mut app = state.app.borrow_mut();
        app.config.move_target_row(6, 4).unwrap();
        app.config.set_target_note_at(6, "new note");
        app.rebuild_target_list();
    }
    assert_eq!(fixture.rect(4).bottom, last.bottom);
    assert!(targets::selection::selected(list, 4) && targets::selection::selected(list, 6));
    send(WM_VSCROLL, SB_LINEUP.0 as usize);
    assert_eq!(state.target_bottom_row.get(), None);
    let exact = 2 * px(TARGET_NOTE_ROW_HEIGHT) + px(TARGET_PLAIN_ROW_HEIGHT);
    assert!(move_pixels(list, edges(0, 0, 180, exact), false));
    send(WM_KEYDOWN, VK_END.0 as usize);
    assert!(targets::selection::selected(list, 9));
    assert_eq!(fixture.rect(7).top, 0);
    assert_eq!(fixture.rect(9).bottom, exact);
    let mut app = state.app.borrow_mut();
    app.config.remove_target_at(6);
    app.rebuild_target_list();
    assert_eq!(app.target_list.bottom_row.get(), None);
}

#[test]
fn wheel_bursts_move_mixed_height_rows_in_one_direction() {
    let mut config = crate::config::AppConfig::default();
    let mut starts = vec![0];
    for i in 0..96 {
        config.add_target(format!("game{i:02}.exe"));
        if i < 20 || i >= 24 && i % 3 == 1 {
            config.set_target_note_at(i, "note");
        }
        starts.push(starts[i] + px(target_row_height(&config.targets[i])));
    }
    let fixture = TestList::hidden(config, [240, 137]);
    let (state, list) = (&fixture.state, fixture.list);
    for i in (0..96).step_by(2) {
        fixture.send(LB_SETSEL, 1, i);
    }
    targets::set_top_row(list, 0);
    let client = win32::client_rect(list).unwrap();
    let bitmap = MemoryBitmap::for_test(client.right, client.bottom);
    let palette = state.app.borrow().theme.palette;
    let pos = || {
        let (row, rect) = targets::target_list_row_at_client_point(list, point(4, 0)).unwrap();
        starts[row] - rect.top
    };
    let wheel_top = |top, height, steps, lines| {
        target_scroll::wheel_top(list, top as isize, 95, height, steps, lines)
    };
    let half_row = starts[1] / 2;
    for (height, lines, expected) in [
        (client.bottom, 0, 0),
        (client.bottom, 1, 1),
        (starts[3] + half_row, u32::MAX, 3),
        (half_row, u32::MAX, 1),
    ] {
        let down = wheel_top(0, height, -1, lines);
        assert_eq!(down, expected);
        assert_eq!(wheel_top(down, height, 1, lines), 0);
    }
    let full_page = starts[20] - starts[17];
    let second_page = starts[1..].partition_point(|&bottom| bottom <= starts[20] + full_page);
    for (top, steps, next) in [
        (20, 1, 17),
        (20, 2, 14),
        (17, -1, 20),
        (17, -2, second_page),
    ] {
        assert_eq!(wheel_top(top, full_page, steps, u32::MAX), next);
    }
    let lines = target_scroll::wheel_lines();
    let end = starts.last().unwrap() - client.bottom;
    for direction in [-1i16, 1] {
        let mut before = pos();
        let mut total = 0;
        for delta in [30, 30, 60, 120, 240, 480, 960, 1920]
            .into_iter()
            .cycle()
            .take(64)
        {
            fixture.wheel(direction * delta);
            let after = pos();
            assert!(
                (after - before) * i32::from(direction) <= 0,
                "delta={delta}: {before} -> {after}"
            );
            if lines != u32::MAX {
                let steps = (total + i32::from(delta)) / 120 - total / 120;
                let first = starts.partition_point(|&y| y < before) as i64;
                let next = first - i64::from(direction) * i64::from(steps) * i64::from(lines);
                assert_eq!(after, starts[next.clamp(0, 95) as usize].min(end));
            }
            total += i32::from(delta);
            before = after;
            let row = targets::top_row(list) as usize;
            let rect = fixture.rect(row);
            fixture.send(WM_PRINTCLIENT, bitmap.dc().0 as usize, 0);
            let selected = row.is_multiple_of(2);
            let expected = palette.contrast_row(selected, false).map_or(
                if selected {
                    palette.selected_row
                } else {
                    palette.panel
                },
                |(bg, _)| bg,
            );
            assert_eq!(
                bitmap.pixel_at(px(10), (rect.top + rect.bottom) / 2),
                expected
            );
        }
        assert_eq!(pos(), if lines != 0 && direction < 0 { end } else { 0 });
    }
}
