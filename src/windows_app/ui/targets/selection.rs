use super::win32;
use windows::Win32::Foundation::{HWND, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_DOWN, VK_END, VK_HOME, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    LB_GETANCHORINDEX, LB_GETCARETINDEX, LB_GETSEL, LB_GETSELCOUNT, LB_GETSELITEMS,
    LB_SELITEMRANGE, LB_SETANCHORINDEX, LB_SETCARETINDEX, LB_SETSEL, WM_CHAR, WM_KEYDOWN,
};

pub(in super::super) fn selected(list: HWND, row: usize) -> bool {
    unsafe { win32::send(list, LB_GETSEL, row, 0).0 > 0 }
}

pub(super) fn count(list: HWND) -> usize {
    unsafe { win32::send(list, LB_GETSELCOUNT, 0, 0).0.max(0) as usize }
}

pub(super) fn selected_rows(list: HWND) -> impl Iterator<Item = usize> {
    let mut rows = vec![0i32; count(list)];
    if !rows.is_empty() {
        let read = read_selected(list, &mut rows);
        rows.truncate(read);
    }
    rows.into_iter().map(|row| row as usize)
}

pub(super) fn caret(list: HWND) -> Option<usize> {
    usize::try_from(unsafe { win32::send(list, LB_GETCARETINDEX, 0, 0).0 }).ok()
}

pub(super) fn anchor(list: HWND) -> Option<usize> {
    usize::try_from(unsafe { win32::send(list, LB_GETANCHORINDEX, 0, 0).0 }).ok()
}

pub(super) fn set_anchor(list: HWND, row: usize) {
    unsafe { win32::send(list, LB_SETANCHORINDEX, row, 0) };
}

pub(super) fn single_selected_row(list: HWND) -> Option<usize> {
    let mut rows = [0; 2];
    (read_selected(list, &mut rows) == 1).then_some(rows[0] as usize)
}

pub(super) fn first_selected_row(list: HWND) -> Option<usize> {
    let mut row = [0];
    (read_selected(list, &mut row) == 1).then_some(row[0] as usize)
}

pub(super) fn nearest_selected_row(list: HWND, from: usize, prefer_below: bool) -> Option<usize> {
    if selected(list, from) {
        return Some(from);
    }
    selected_rows(list).min_by_key(|&row| {
        (
            row.abs_diff(from),
            if prefer_below { row < from } else { row > from },
        )
    })
}

pub(super) fn prepare_navigation(list: HWND, message: u32, key: WPARAM) {
    let forward = match (message, VIRTUAL_KEY(key.0 as u16)) {
        (WM_KEYDOWN, VK_DOWN | VK_RIGHT | VK_NEXT | VK_END) => true,
        (WM_KEYDOWN, VK_UP | VK_LEFT | VK_PRIOR | VK_HOME) => false,
        (WM_CHAR, _) if key.0 > 0x20 => true,
        _ => return,
    };
    // Ctrl 클릭으로 선택을 해제해도 스크롤이 튀지 않도록 탐색 키를 누를 때 기준 행을 맞춤
    if let Some(from) = caret(list)
        && let Some(row) = nearest_selected_row(list, from, forward)
        && row != from
    {
        move_caret(list, row);
    }
}

fn read_selected(list: HWND, rows: &mut [i32]) -> usize {
    unsafe {
        win32::send(list, LB_GETSELITEMS, rows.len(), rows.as_mut_ptr() as isize)
            .0
            .max(0) as usize
    }
}

pub(super) fn mark(list: HWND, row: usize, selected: bool) {
    unsafe { win32::send(list, LB_SETSEL, selected as usize, row as isize) };
}

pub(super) fn move_caret(list: HWND, row: usize) {
    set_caret_and_anchor(list, row, row);
}

fn set_caret_and_anchor(list: HWND, row: usize, anchor: usize) {
    unsafe {
        win32::send(list, LB_SETCARETINDEX, row, 0);
    }
    set_anchor(list, anchor);
}

pub(super) fn extend_to(list: HWND, row: usize, additive: bool) {
    let from = anchor(list)
        .and_then(|anchor| nearest_selected_row(list, anchor, row > anchor))
        .unwrap_or(row);
    if !additive {
        select_only(list, None);
    }
    let range = from.min(row) | (from.max(row) << 16);
    unsafe { win32::send(list, LB_SELITEMRANGE, 1, range as isize) };
    set_caret_and_anchor(list, row, from);
}

pub(in super::super) fn select_only(list: HWND, row: Option<usize>) {
    if count(list) > 0 {
        unsafe { win32::send(list, LB_SETSEL, 0, -1) };
    }
    if let Some(row) = row {
        move_caret(list, row);
        mark(list, row, true);
    }
}
