use super::window_rect;
use crate::windows_app::ui::{
    geometry::{edges, move_pixels, point, positive_rect_size, span_at_center},
    theme::px,
};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::Graphics::Gdi::{DeleteObject, HRGN, SetWindowRgn};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem};
use windows::Win32::UI::WindowsAndMessaging::{MoveWindow, WINDOW_EX_STYLE, WINDOW_STYLE};

/// SetWindowRgn 성공 시 영역 소유권은 Windows로 넘어감. 실패한 경우에만 직접 해제
pub(crate) fn set_region(hwnd: HWND, region: HRGN, redraw: bool) -> bool {
    if region.is_invalid() {
        return false;
    }
    unsafe {
        if SetWindowRgn(hwnd, Some(region), redraw) != 0 {
            return true;
        }
        let _ = DeleteObject(region.into());
    }
    false
}

pub(crate) fn control_rect_in_parent(parent: HWND, control: HWND) -> Option<RECT> {
    let rect = window_rect(control)?;
    let mut top_left = point(rect.left, rect.top);
    let mut bottom_right = point(rect.right, rect.bottom);
    let converted = unsafe {
        ScreenToClient(parent, &mut top_left).as_bool()
            && ScreenToClient(parent, &mut bottom_right).as_bool()
    };
    converted.then(|| edges(top_left.x, top_left.y, bottom_right.x, bottom_right.y))
}

pub(crate) fn centered_single_line_edit_rect(
    bounds: RECT,
    text_height: i32,
    left_inset: i32,
    right_inset: i32,
    vertical_inset: i32,
    height_padding: i32,
    optical_offset_y: i32,
) -> RECT {
    let (width, height) = positive_rect_size(bounds);
    let vertical_inset = vertical_inset.max(0).min(height / 2);
    let available_height = height.saturating_sub(vertical_inset * 2).max(1);
    let edit_height = text_height
        .max(1)
        .saturating_add(height_padding.max(0))
        .clamp(1, available_height);
    let left = bounds
        .left
        .saturating_add(left_inset.max(0).min(width.saturating_sub(1)));
    let right = bounds
        .right
        .saturating_sub(right_inset.max(0))
        .max(left.saturating_add(1));
    let (top, edit_height) = span_at_center(bounds.top.saturating_add(bounds.bottom), edit_height);
    let top = top.saturating_add(optical_offset_y);
    edges(left, top, right, top.saturating_add(edit_height))
}

pub(crate) fn move_logical(hwnd: HWND, bounds: [i32; 4], repaint: bool) -> bool {
    let [x, y, width, height] = scaled_control_rect(bounds);
    unsafe { MoveWindow(hwnd, x, y, width, height, repaint).is_ok() }
}

/// 위치와 높이를 따로 반올림하면 옆 컨트롤과 중심이 반 픽셀 어긋날 수 있음
pub(crate) fn center_control_vertically(
    parent: HWND,
    control: HWND,
    center_twice: i32,
    preferred_logical_height: i32,
) -> Option<POINT> {
    let (top, height) = span_at_center(center_twice, px(preferred_logical_height));
    let rect = control_rect_in_parent(parent, control)?;
    let bounds = edges(rect.left, top, rect.right, top.saturating_add(height));
    move_pixels(control, bounds, false).then_some(point(rect.left, top))
}

pub(crate) fn window_size_for_client_area(
    client_width: i32,
    client_height: i32,
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
) -> (i32, i32) {
    let (width, height) = (client_width.max(1), client_height.max(1));
    let mut rect = edges(0, 0, width, height);
    let adjusted = unsafe {
        AdjustWindowRectExForDpi(&mut rect, style, false, ex_style, GetDpiForSystem()).is_ok()
    };
    if adjusted {
        positive_rect_size(rect)
    } else {
        (width, height)
    }
}

pub(crate) fn window_frame_size(style: WINDOW_STYLE) -> (i32, i32) {
    let (width, height) = window_size_for_client_area(1, 1, style, WINDOW_EX_STYLE(0));
    (width - 1, height - 1)
}

pub(super) fn scaled_control_rect([x, y, width, height]: [i32; 4]) -> [i32; 4] {
    let (x, width) = scaled_span(x, width, px);
    let (y, height) = scaled_span(y, height, px);
    [x, y, width, height]
}

fn scaled_span(origin: i32, extent: i32, scale: impl Fn(i32) -> i32) -> (i32, i32) {
    let start = scale(origin);
    if extent <= 0 {
        return (start, 0);
    }
    let end = scale(origin.saturating_add(extent));
    (start, end.saturating_sub(start).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scale_for_test(value: i32, scale: i32) -> i32 {
        ((value as i64 * scale as i64 + 500) / 1_000) as i32
    }

    #[test]
    fn scaled_adjacent_spans_share_the_same_edge() {
        for scale in 1_000..=3_000 {
            let (first_x, first_width) = scaled_span(20, 442, |value| scale_for_test(value, scale));
            let (second_x, _) = scaled_span(462, 15, |value| scale_for_test(value, scale));

            assert_eq!(first_x + first_width, second_x, "scale {scale}");
        }
    }

    #[test]
    fn scaled_zero_extent_stays_zero() {
        let (_, width) = scaled_span(624, 0, |value| scale_for_test(value, 1_375));

        assert_eq!(width, 0);
    }

    #[test]
    fn single_line_edit_rect_centers_text_with_explicit_optical_offset() {
        let rect = centered_single_line_edit_rect(edges(10, 20, 210, 52), 16, 8, 6, 1, 2, 1);

        assert_eq!(rect.left, 18);
        assert_eq!(rect.right, 204);
        assert_eq!(rect.top, 28);
        assert_eq!(rect.bottom, 46);
    }

    #[test]
    fn single_line_edit_rect_keeps_an_exact_center_when_slack_is_odd() {
        let bounds = edges(10, 20, 210, 53);
        let rect = centered_single_line_edit_rect(bounds, 16, 8, 6, 1, 2, 0);

        assert_eq!(rect.left, 18);
        assert_eq!(rect.right, 204);
        assert_eq!(rect.top + rect.bottom, bounds.top + bounds.bottom);
        assert_eq!(rect.bottom - rect.top, 19);
    }
}
