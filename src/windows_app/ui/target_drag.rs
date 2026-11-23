use super::AppWindow;
use super::geometry::lparam_point;
use super::target_scroll::{last_row_fits, wheel_lines, wheel_steps, wheel_top};
use super::targets::{focus_clicked_row, set_top_row, target_list_row_at_client_point, top_row};
use super::theme::{mix_colors, px};
use super::win32::client_rect;
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetCapture, ReleaseCapture, SetCapture};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_DOWN, VK_LWIN, VK_MENU, VK_RWIN, VK_SHIFT,
    VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, KillTimer, MSG, SetTimer, WM_KEYDOWN, WM_TIMER,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXDRAG, SM_CYDRAG, WM_CANCELMODE, WM_CAPTURECHANGED, WM_KILLFOCUS,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
};

const SCROLL_TIMER: usize = 0x554d;

enum DragScroll {
    Edge,
    Wheel(i32),
}

fn cursor_in_column(point: POINT, client: RECT) -> bool {
    (client.left..client.right).contains(&point.x)
}

fn vertical_drop_destination(y: i32, client: RECT, last: usize) -> Option<usize> {
    if y < client.top {
        Some(0)
    } else if y >= client.bottom {
        Some(last)
    } else {
        None
    }
}

#[derive(Clone, Copy)]
pub(super) struct TargetDrag {
    source: usize,
    click: Option<POINT>,
    destination: Option<usize>,
    wheel_remainder: i32,
}

impl TargetDrag {
    fn active(&self) -> bool {
        self.click.is_none()
    }

    fn position(self) -> usize {
        self.destination.unwrap_or(self.source)
    }

    fn moved_rows(self, destination: Option<usize>) -> std::ops::Range<usize> {
        let from = self.position();
        let to = destination.unwrap_or(self.source);
        from.min(to)..from.max(to) + 1
    }

    pub(super) fn source_at(self, row: usize) -> usize {
        let to = self.position();
        if row == to {
            self.source
        } else if (self.source..to).contains(&row) {
            row + 1
        } else if row > to && row <= self.source {
            row - 1
        } else {
            row
        }
    }
}

pub(super) fn preview_ink(ink: COLORREF, surface: COLORREF) -> COLORREF {
    COLORREF(mix_colors(ink, surface, 1, 4).0 & 0x00ff_ffff)
}

pub(super) enum DragInput {
    Move(POINT),
    Drop(POINT),
    Wheel(i32, POINT),
    EdgeTimer,
    Cancel,
}

impl DragInput {
    pub(super) fn from_message(message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<Self> {
        Some(match message {
            WM_MOUSEMOVE => Self::Move(lparam_point(lparam)),
            WM_LBUTTONUP => Self::Drop(lparam_point(lparam)),
            WM_MOUSEWHEEL => Self::wheel(wparam, lparam),
            WM_TIMER if wparam.0 == SCROLL_TIMER => Self::EdgeTimer,
            WM_CAPTURECHANGED | WM_CANCELMODE | WM_KILLFOCUS => Self::Cancel,
            _ => return None,
        })
    }

    fn wheel(wparam: WPARAM, lparam: LPARAM) -> Self {
        let delta = super::win32::hiword(wparam.0 as u32) as i16;
        Self::Wheel(i32::from(delta), lparam_point(lparam))
    }
}

impl AppWindow {
    pub(super) fn begin_target_drag(&mut self, list: HWND, source: usize, start: POINT) -> bool {
        if !self.runtime.active()
            || self.target_list.rows.len() < 2
            || self.target_list.rows.len() != self.config.targets.len()
        {
            return false;
        }
        self.hide_process_results();
        focus_clicked_row(list, Some(source));
        unsafe { SetCapture(list) };
        self.target_drag = Some(TargetDrag {
            source,
            click: Some(start),
            destination: Some(source),
            wheel_remainder: 0,
        });
        true
    }

    pub(super) fn handle_target_drag(&mut self, list: HWND, input: DragInput) -> bool {
        let Some(mut drag) = self.target_drag else {
            return false;
        };
        if unsafe { GetCapture() } != list || !self.runtime.active() {
            self.cancel_target_drag();
            return false;
        }
        match input {
            DragInput::Move(point) => {
                if let Some(start) = drag.click {
                    let dx = unsafe { GetSystemMetrics(SM_CXDRAG) }.max(1);
                    let dy = unsafe { GetSystemMetrics(SM_CYDRAG) }.max(1);
                    if (point.x - start.x).abs() < dx && (point.y - start.y).abs() < dy {
                        return true;
                    }
                    drag.click = None;
                    self.target_drag = Some(drag);
                    self.redraw_target_list();
                    unsafe {
                        SetTimer(Some(list), SCROLL_TIMER, 100, None);
                    }
                }
                self.update_drag_preview(list, point, None);
            }
            DragInput::Wheel(delta, mut point) if drag.active() => {
                let steps = wheel_steps(&mut drag.wheel_remainder, delta);
                self.target_drag = Some(drag);
                if steps != 0 && unsafe { ScreenToClient(list, &mut point).as_bool() } {
                    self.update_drag_preview(list, point, Some(DragScroll::Wheel(steps)));
                }
            }
            DragInput::Wheel(..) => return false,
            DragInput::EdgeTimer => {
                let mut cursor = POINT::default();
                if drag.active()
                    && unsafe { GetCursorPos(&mut cursor) }.is_ok()
                    && unsafe { ScreenToClient(list, &mut cursor) }.as_bool()
                {
                    self.update_drag_preview(list, cursor, Some(DragScroll::Edge));
                }
            }
            DragInput::Drop(point) => {
                let destination = if drag.active() {
                    self.update_drag_preview(list, point, None);
                    self.reload_config_if_changed();
                    self.target_drag.and_then(|current| current.destination)
                } else {
                    None
                };
                self.cancel_target_drag();
                if let Some(to) = destination
                    && let Some(movement) = self.config.move_target_row(drag.source, to)
                {
                    self.save_target_move(movement);
                }
            }
            DragInput::Cancel => {
                self.cancel_target_drag();
                return false;
            }
        }
        true
    }

    pub(super) fn preview_source_row(&self, row: usize) -> usize {
        self.target_drag.map_or(row, |drag| drag.source_at(row))
    }

    pub(super) fn handle_target_reorder_key(&mut self, msg: &MSG) -> bool {
        let list = self.controls.target_list;
        let key = VIRTUAL_KEY(msg.wParam.0 as u16);
        if msg.message != WM_KEYDOWN || msg.hwnd != list || !matches!(key, VK_UP | VK_DOWN) {
            return false;
        }
        let pressed = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) < 0 };
        if list.is_invalid()
            || unsafe { GetFocus() } != list
            || !pressed(VK_CONTROL)
            || [VK_SHIFT, VK_MENU, VK_LWIN, VK_RWIN]
                .into_iter()
                .any(pressed)
        {
            return false;
        }
        if self.runtime.active()
            && !self.runtime.live.ending()
            && self.target_drag.is_none()
            && let Some(target) = self.selected_target()
        {
            // 설정을 다시 읽으면 행 순서가 바뀔 수 있어 파일명과 PID를 먼저 보관
            let selected = target.owned_identity();
            let identity = selected.key();
            self.reload_config_if_changed();
            if self.target_list.rows.len() == self.config.targets.len()
                && !self.runtime.live.ending()
                && let Some(movement) = self.config.step_target(identity, key == VK_DOWN)
            {
                self.save_target_move(movement);
            } else if !self.config.contains_normalized_target(identity) {
                self.clear_target_selection();
            }
        }
        true
    }

    fn save_target_move(&mut self, movement: crate::config::TargetMove) {
        let list = self.controls.target_list;
        self.config_store.target_move = Some(movement);
        let top = top_row(list);
        let saved = self.save_config();
        let movement = self.config_store.target_move.take().unwrap();
        if !saved {
            movement.roll_back(&mut self.config, self.config_store.persisted());
        }
        self.refresh_target_list();
        set_top_row(list, top.max(0) as usize);
        self.select_target_by_identity(movement.target.key());
    }

    pub(super) fn preview_selected_row(&self) -> Option<usize> {
        self.target_drag
            .filter(TargetDrag::active)
            .map(TargetDrag::position)
    }

    pub(super) fn handle_target_drag_wheel(&mut self, msg: &MSG) -> bool {
        // 드래그 중에도 휠 메시지는 마우스 아래의 다른 창으로 갈 수 있음
        msg.message == WM_MOUSEWHEEL
            && self.target_drag.is_some_and(|drag| drag.active())
            && self.handle_target_drag(
                self.controls.target_list,
                DragInput::wheel(msg.wParam, msg.lParam),
            )
    }

    fn update_drag_preview(&mut self, list: HWND, point: POINT, scroll: Option<DragScroll>) {
        let Some((drag, client)) = self.target_drag.zip(client_rect(list)) else {
            return;
        };
        let count = self.target_list.rows.len();
        let Some(last) = count.checked_sub(1) else {
            return;
        };
        let scroll_to = |top, next| {
            if top != next as isize && !(next as isize > top && last_row_fits(list, last, client)) {
                set_top_row(list, next);
            }
        };
        let in_column = cursor_in_column(point, client);
        if in_column && let Some(to) = vertical_drop_destination(point.y, client, last) {
            self.set_preview_destination(Some(to));
            scroll_to(top_row(list), to);
            return;
        }
        if let Some(scroll) = scroll {
            let top = top_row(list);
            let next = match scroll {
                DragScroll::Edge if in_column => {
                    let next = if point.y < client.top + px(12) {
                        top - 1
                    } else if point.y >= client.bottom - px(12) {
                        top + 1
                    } else {
                        top
                    };
                    usize::try_from(next).ok().filter(|&row| row <= last)
                }
                DragScroll::Wheel(steps) => Some(wheel_top(
                    list,
                    top,
                    last,
                    client.bottom,
                    steps,
                    wheel_lines(),
                )),
                _ => None,
            };
            if let Some(next) = next {
                scroll_to(top, next);
            }
        }
        let slot = in_column.then(|| {
            target_list_row_at_client_point(list, point).map_or(count, |(row, rect)| {
                let midpoint = rect.top + (rect.bottom - rect.top) / 2;
                row + usize::from(point.y >= midpoint)
            })
        });
        let to = slot.map(|s| s - usize::from(s > drag.position()));
        self.set_preview_destination(to);
    }

    fn set_preview_destination(&mut self, destination: Option<usize>) {
        if let Some(drag) = &mut self.target_drag
            && drag.destination != destination
        {
            let rows = drag.moved_rows(destination);
            drag.destination = destination;
            self.sync_target_row_heights(rows);
            self.redraw_target_list();
        }
    }

    pub(super) fn cancel_target_drag(&mut self) {
        let Some(drag) = self.target_drag.take() else {
            return;
        };
        if drag.destination != Some(drag.source) {
            self.sync_target_row_heights(drag.moved_rows(None));
        }
        let list = self.controls.target_list;
        unsafe {
            let _ = KillTimer(Some(list), SCROLL_TIMER);
            if GetCapture() == list {
                let _ = ReleaseCapture();
            }
        }
        if drag.active() {
            self.redraw_target_list();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::geometry::edges;
    use super::*;
    use crate::config::AppConfig;

    #[test]
    fn vertical_overshoot_holds_the_end_row_until_reentry() {
        let client = edges(2, 3, 120, 83);
        for x in [client.left, 60, client.right - 1] {
            for (y, expected) in [
                (-100, Some(0)),
                (2, Some(0)),
                (3, None),
                (82, None),
                (83, Some(6)),
                (200, Some(6)),
            ] {
                assert!(cursor_in_column(POINT { x, y }, client));
                assert_eq!(vertical_drop_destination(y, client, 6), expected);
            }
        }
        for x in [client.left - 1, client.right] {
            for y in [2, 42, 83] {
                assert!(!cursor_in_column(POINT { x, y }, client));
            }
        }
    }

    #[test]
    fn preview_matches_the_committed_move_for_every_row_and_destination() {
        let mut config = AppConfig::default();
        for name in ["b.exe", "a.exe", "d.exe", "c.exe"] {
            config.add_target(name);
        }
        config.move_target_row(0, 2);
        let original = config.target_display_order();
        for source in 0..original.len() {
            for to in 0..original.len() {
                let drag = TargetDrag {
                    source,
                    destination: Some(to),
                    click: None,
                    wheel_remainder: 0,
                };
                let preview: Vec<_> = (0..original.len())
                    .map(|r| original[drag.source_at(r)])
                    .collect();
                let mut committed = config.clone();
                committed.move_target_row(source, to);
                assert_eq!(preview, committed.target_display_order());
                assert_eq!(preview[to], original[source]);
                let cancelled = TargetDrag {
                    destination: None,
                    ..drag
                };
                assert!((0..original.len()).all(|r| cancelled.source_at(r) == r));
                for destination in (0..original.len()).map(Some).chain([None]) {
                    let next = TargetDrag {
                        destination,
                        ..drag
                    };
                    let moved = drag.moved_rows(destination);
                    for row in (0..original.len()).filter(|row| !moved.contains(row)) {
                        assert_eq!(drag.source_at(row), next.source_at(row));
                    }
                }
            }
        }
    }
}
