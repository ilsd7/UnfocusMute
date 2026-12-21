use super::super::prelude::*;
use super::{LineMetrics, window_rect};
use crate::windows_app::ui::geometry::{move_pixels, positive_rect_size, span_at_center};
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForSystem};

pub(in super::super) fn window_region(hwnd: HWND) -> Option<Owned<HRGN>> {
    let region = unsafe { Owned::new(CreateRectRgn(0, 0, 0, 0)) };
    (!region.is_invalid() && unsafe { GetWindowRgn(hwnd, *region) }.0 != 0).then_some(region)
}

/// SetWindowRgn 성공 시 영역 소유권은 Windows로 넘어감. 실패한 경우에만 직접 해제
pub(in super::super) fn set_region(hwnd: HWND, region: HRGN, redraw: bool) -> bool {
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

pub(in super::super) fn control_rect_in_parent(parent: HWND, control: HWND) -> Option<RECT> {
    let rect = window_rect(control)?;
    let mut top_left = point(rect.left, rect.top);
    let mut bottom_right = point(rect.right, rect.bottom);
    let converted = unsafe {
        ScreenToClient(parent, &mut top_left).as_bool()
            && ScreenToClient(parent, &mut bottom_right).as_bool()
    };
    converted.then(|| edges(top_left.x, top_left.y, bottom_right.x, bottom_right.y))
}

pub(in super::super) fn single_line_edit_rect(
    bounds: RECT,
    metrics: Option<LineMetrics>,
    (left_inset, right_inset): (i32, i32),
    scale: impl Fn(i32) -> i32,
) -> RECT {
    let (width, height) = positive_rect_size(bounds);
    let border = scale(1).max(1).min(height / 2);
    let available = (height - 2 * border).max(1);
    let (edit_height, center) = metrics.map_or((available, available), |line| {
        (
            line.height.saturating_add(scale(2)).min(available),
            line.body_center_twice,
        )
    });
    let left = bounds.left.saturating_add(left_inset.clamp(0, width - 1));
    let right = bounds
        .right
        .saturating_sub(right_inset.max(0))
        .max(left.saturating_add(1));
    let offset = ((available - center) / 2).clamp(0, available - edit_height);
    let top = bounds.top.saturating_add(border + offset);
    edges(left, top, right, top.saturating_add(edit_height))
}

pub(in super::super) fn move_logical(hwnd: HWND, bounds: [i32; 4], repaint: bool) -> bool {
    let [x, y, width, height] = scaled_control_rect(bounds);
    unsafe { MoveWindow(hwnd, x, y, width, height, repaint).is_ok() }
}

/// 위치와 높이를 따로 반올림하면 옆 컨트롤과 중심이 반 픽셀 어긋날 수 있음
pub(in super::super) fn center_control_vertically(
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

pub(in super::super) fn window_size_for_client_area(
    client_width: i32,
    client_height: i32,
    style: WINDOW_STYLE,
) -> (i32, i32) {
    let (width, height) = (client_width.max(1), client_height.max(1));
    let mut rect = edges(0, 0, width, height);
    let adjusted = unsafe {
        AdjustWindowRectExForDpi(
            &mut rect,
            style,
            false,
            WINDOW_EX_STYLE(0),
            GetDpiForSystem(),
        )
        .is_ok()
    };
    if adjusted {
        positive_rect_size(rect)
    } else {
        (width, height)
    }
}

pub(in super::super) fn window_frame_size(style: WINDOW_STYLE) -> (i32, i32) {
    let (width, height) = window_size_for_client_area(1, 1, style);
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

    #[test]
    fn adjacent_spans_share_the_same_edge_even_at_fractional_scales() {
        for milli in 1_000..=3_000 {
            let scale = |n| (n * milli + 500) / 1_000;
            let (x, w) = scaled_span(20, 442, scale);
            assert_eq!(x + w, scaled_span(462, 15, scale).0, "scale {milli}");
            assert_eq!(scaled_span(624, 0, scale), (scale(624), 0));
        }
    }

    #[test]
    fn edit_centers_the_font_body_and_stays_inside_the_frame() {
        let line = LineMetrics {
            height: 25,
            body_center_twice: 27,
        };
        let rect = |height, milli| {
            let bounds = edges(10, 20, 210, 20 + height);
            single_line_edit_rect(bounds, Some(line), (8, 6), |n| (n * milli + 500) / 1000)
        };
        for scale in [1499, 1500] {
            assert_eq!(rect(48, scale), edges(18, 30, 204, 58));
        }
        assert_eq!(rect(24, 1500), edges(18, 22, 204, 42));
    }
}
