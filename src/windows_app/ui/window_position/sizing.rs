use crate::config::WindowSize;
use crate::windows_app::ui::{
    constants::{MAIN_WINDOW_STYLE, WINDOW_HEIGHT, WINDOW_WIDTH},
    geometry::{SCALE_BASE, point, positive_rect_size, scale_extent},
    theme::system_px,
    win32::window_frame_size,
};
use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    WMSZ_BOTTOM, WMSZ_BOTTOMLEFT, WMSZ_BOTTOMRIGHT, WMSZ_LEFT, WMSZ_TOP, WMSZ_TOPLEFT,
    WMSZ_TOPRIGHT,
};

pub(super) const DEFAULT_USER_UI_SCALE: i32 = SCALE_BASE;

#[derive(Clone, Copy)]
pub(super) struct ClientCanvas {
    pub(super) width: i32,
    pub(super) height: i32,
    pub(super) nonclient_width: i32,
    pub(super) nonclient_height: i32,
}

impl ClientCanvas {
    pub(super) fn track_limits(self, work_area: RECT) -> (POINT, POINT) {
        let max = self.maximum_outer_size(work_area);
        let (width, height) = self.outer_size(DEFAULT_USER_UI_SCALE);
        (point(width.clamp(1, max.x), height.clamp(1, max.y)), max)
    }

    pub(super) fn maximum_outer_size(self, work_area: RECT) -> POINT {
        let (work_width, work_height) = positive_rect_size(work_area);
        let (width, height) = self.remove_frame(work_width, work_height);
        let (width, height) = (width.max(1), height.max(1));
        let (width, height) = self.add_frame(
            width.min(scale_extent(height, self.width, self.height)),
            height.min(scale_extent(width, self.height, self.width)),
        );
        point(width.clamp(1, work_width), height.clamp(1, work_height))
    }

    pub(super) fn outer_size(self, scale: i32) -> (i32, i32) {
        self.add_frame(scale_i32(self.width, scale), scale_i32(self.height, scale))
    }

    pub(super) fn scale_for_client(self, width: i32, height: i32) -> i32 {
        ratio_milli(width, self.width).min(ratio_milli(height, self.height))
    }

    fn add_frame(self, width: i32, height: i32) -> (i32, i32) {
        (
            width.saturating_add(self.nonclient_width),
            height.saturating_add(self.nonclient_height),
        )
    }

    fn remove_frame(self, width: i32, height: i32) -> (i32, i32) {
        (
            width.saturating_sub(self.nonclient_width),
            height.saturating_sub(self.nonclient_height),
        )
    }
}

pub(super) fn fitted_user_scale(
    requested_scale: i32,
    work_area: RECT,
    canvas: ClientCanvas,
) -> i32 {
    let (width, height) = positive_rect_size(work_area);
    let (width, height) = canvas.remove_frame(width, height);
    let maximum_scale = canvas.scale_for_client(width, height);
    let minimum_scale = DEFAULT_USER_UI_SCALE.min(maximum_scale);
    requested_scale.clamp(minimum_scale, maximum_scale)
}

pub(super) fn user_scale_for_logical_size(size: WindowSize) -> i32 {
    // 이전 버전 설정의 창 크기는 660x550 기준
    let old_zoom = ratio_milli(size.width, 660);
    if (size.height - scale_i32(550, old_zoom)).abs() <= 1 {
        return old_zoom;
    }
    ratio_milli(size.width, WINDOW_WIDTH).min(ratio_milli(size.height, WINDOW_HEIGHT))
}

pub(super) fn constrain_rect_to_client_aspect(
    rect: &mut RECT,
    edge: u32,
    canvas: ClientCanvas,
    (min, max): (POINT, POINT),
) {
    let (outer_width, outer_height) = positive_rect_size(*rect);
    let (width, height) = canvas.remove_frame(outer_width, outer_height);
    let (width, height) = (width.max(1), height.max(1));
    let requested_scale = match edge {
        WMSZ_TOP | WMSZ_BOTTOM => ratio_milli(height, canvas.height),
        WMSZ_TOPLEFT | WMSZ_TOPRIGHT | WMSZ_BOTTOMLEFT | WMSZ_BOTTOMRIGHT => {
            projected_scale_milli(width, height, canvas.width, canvas.height)
        }
        _ => ratio_milli(width, canvas.width),
    };
    let (min_width, min_height) = canvas.remove_frame(min.x, min.y);
    let (max_width, max_height) = canvas.remove_frame(max.x, max.y);
    let minimum_scale = ratio_milli_bound(min_width, canvas.width, true).max(ratio_milli_bound(
        min_height,
        canvas.height,
        true,
    ));
    let maximum_scale = ratio_milli_bound(max_width, canvas.width, false)
        .min(ratio_milli_bound(max_height, canvas.height, false))
        .max(minimum_scale);
    let scale = requested_scale.clamp(minimum_scale, maximum_scale);
    let (width, height) = canvas.outer_size(scale);
    let width = width.clamp(min.x, max.x);
    let height = height.clamp(min.y, max.y);

    if matches!(edge, WMSZ_LEFT | WMSZ_TOPLEFT | WMSZ_BOTTOMLEFT) {
        rect.left = rect.right.saturating_sub(width);
    } else {
        rect.right = rect.left.saturating_add(width);
    }
    if matches!(edge, WMSZ_TOP | WMSZ_TOPLEFT | WMSZ_TOPRIGHT) {
        rect.top = rect.bottom.saturating_sub(height);
    } else {
        rect.bottom = rect.top.saturating_add(height);
    }
}

fn projected_scale_milli(width: i32, height: i32, base_width: i32, base_height: i32) -> i32 {
    let base_width = i64::from(base_width);
    let base_height = i64::from(base_height);
    let dot = i64::from(width) * base_width + i64::from(height) * base_height;
    let squared_length = base_width * base_width + base_height * base_height;
    ((dot * i64::from(SCALE_BASE) + squared_length / 2) / squared_length)
        .clamp(1, i64::from(i32::MAX)) as i32
}

pub(super) fn main_client_canvas() -> ClientCanvas {
    let (nonclient_width, nonclient_height) = window_frame_size(MAIN_WINDOW_STYLE);
    ClientCanvas {
        width: system_px(WINDOW_WIDTH)
            .saturating_sub(nonclient_width)
            .max(1),
        height: system_px(WINDOW_HEIGHT)
            .saturating_sub(nonclient_height)
            .max(1),
        nonclient_width,
        nonclient_height,
    }
}

fn ratio_milli(value: i32, base: i32) -> i32 {
    if value <= 0 || base <= 0 {
        return SCALE_BASE;
    }
    scale_extent(value, SCALE_BASE, base)
}

fn ratio_milli_bound(value: i32, base: i32, round_up: bool) -> i32 {
    if value <= 0 || base <= 0 {
        return SCALE_BASE;
    }
    let base = i64::from(base);
    let padding = if round_up { base - 1 } else { 0 };
    let ratio = (i64::from(value) * i64::from(SCALE_BASE) + padding) / base;
    ratio.clamp(1, i64::from(i32::MAX)) as i32
}

pub(super) fn scale_i32(value: i32, scale: i32) -> i32 {
    scale_extent(value, scale, SCALE_BASE)
}
