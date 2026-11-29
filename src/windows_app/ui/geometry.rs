use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    MoveWindow, SET_WINDOW_POS_FLAGS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SetWindowPos,
};

pub(super) const SCALE_BASE: i32 = 1_000;

pub(super) fn scale_extent(value: i32, numerator: i32, denominator: i32) -> i32 {
    let scaled = i64::from(value) * i64::from(numerator) + i64::from(denominator / 2);
    (scaled / i64::from(denominator)).clamp(1, i64::from(i32::MAX)) as i32
}

pub(super) const fn edges(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
    RECT {
        left,
        top,
        right,
        bottom,
    }
}

pub(super) fn scale_edges(rect: RECT, scale: impl Fn(i32) -> i32) -> RECT {
    edges(
        scale(rect.left),
        scale(rect.top),
        scale(rect.right),
        scale(rect.bottom),
    )
}

pub(super) const fn rect_size(rect: RECT) -> (i32, i32) {
    (
        rect.right.saturating_sub(rect.left),
        rect.bottom.saturating_sub(rect.top),
    )
}

pub(super) fn positive_rect_size(rect: RECT) -> (i32, i32) {
    let (width, height) = rect_size(rect);
    (width.max(1), height.max(1))
}

pub(super) const fn point(x: i32, y: i32) -> POINT {
    POINT { x, y }
}

pub(super) fn move_pixels(hwnd: HWND, rect: RECT, repaint: bool) -> bool {
    let (width, height) = positive_rect_size(rect);
    unsafe { MoveWindow(hwnd, rect.left, rect.top, width, height, repaint) }.is_ok()
}

pub(super) fn pixel_bounds(rect: RECT) -> [i32; 4] {
    let (width, height) = rect_size(rect);
    [rect.left, rect.top, width, height]
}

pub(super) fn position_pixels(
    hwnd: HWND,
    [x, y, width, height]: [i32; 4],
    after: Option<HWND>,
    mut flags: SET_WINDOW_POS_FLAGS,
) -> windows::core::Result<()> {
    if after.is_none() {
        flags |= SWP_NOZORDER;
    }
    unsafe { SetWindowPos(hwnd, after, x, y, width, height, flags | SWP_NOACTIVATE) }
}

pub(super) fn place_after(hwnd: HWND, other: HWND) -> windows::core::Result<()> {
    position_pixels(hwnd, [0; 4], Some(other), SWP_NOMOVE | SWP_NOSIZE)
}

pub(super) const fn inset(r: RECT, x: i32, y: i32) -> RECT {
    edges(r.left + x, r.top + y, r.right - x, r.bottom - y)
}

/// 양 끝을 정수 좌표에 두고도 중심이 맞도록 필요하면 길이를 1픽셀 늘림
pub(super) fn span_at_center(center_twice: i32, preferred_extent: i32) -> (i32, i32) {
    let extent = preferred_extent.max(1);
    let offset = center_twice - extent;
    (offset.div_euclid(2), extent + offset.rem_euclid(2))
}

pub(super) fn point_lparam(point: POINT) -> LPARAM {
    let x = u32::from(point.x as u16);
    let y = u32::from(point.y as u16);
    LPARAM(((y << 16) | x) as isize)
}

pub(super) fn lparam_point(value: LPARAM) -> POINT {
    point(i32::from(value.0 as i16), i32::from((value.0 >> 16) as i16))
}

pub(super) fn point_is_in_rect(point: POINT, rect: RECT) -> bool {
    point.x >= rect.left && point.x < rect.right && point.y >= rect.top && point.y < rect.bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_at_center_preserves_the_center_for_even_and_odd_extents() {
        for center_twice in [-5, -4, 4, 5] {
            for preferred_extent in [3, 4] {
                let (start, extent) = span_at_center(center_twice, preferred_extent);
                assert_eq!(2 * start + extent, center_twice);
                assert!(matches!(extent - preferred_extent, 0 | 1));
            }
        }
    }

    #[test]
    fn packed_mouse_coordinates_use_signed_words_and_exclusive_edges() {
        let rect = edges(-30, -20, 10, 40);
        for (p, inside) in [
            (point(-30, -20), true),
            (point(9, 39), true),
            (point(10, -20), false),
            (point(-30, 40), false),
        ] {
            let decoded = lparam_point(point_lparam(p));
            assert_eq!(decoded, p);
            assert_eq!(point_is_in_rect(decoded, rect), inside);
        }
    }
}
