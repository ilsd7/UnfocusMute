mod sizing;
use sizing::{
    ClientCanvas, DEFAULT_USER_UI_SCALE, constrain_rect_to_client_aspect, fitted_user_scale,
    main_client_canvas, scale_i32, user_scale_for_logical_size,
};

use super::constants::{WINDOW_HEIGHT, WINDOW_WIDTH};
use super::geometry::{edges, rect_size};
use super::theme::{px, set_user_ui_scale, system_px, user_ui_scale};
use super::win32::{window_frame_size, window_rect as native_window_rect};
use crate::config::{AppConfig, WindowPosition, WindowSize};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromRect,
    MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, MINMAXINFO, SM_CXSCREEN, SM_CYSCREEN, SPI_GETWORKAREA,
    SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

const MIN_VISIBLE_EDGE: i32 = 80;

type InitialWindowPlacement = (WindowPosition, WindowSize);

pub(super) fn initial_window_placement(config: &AppConfig) -> InitialWindowPlacement {
    let requested_scale = config
        .window_size
        .map(user_scale_for_logical_size)
        .unwrap_or(DEFAULT_USER_UI_SCALE);
    let (placement, scale) = resolve_initial_placement(
        config.window_position,
        requested_scale,
        main_client_canvas(),
        primary_work_area_rect,
        nearest_monitor_work_area_for_rect,
        scale_i32(system_px(MIN_VISIBLE_EDGE), requested_scale),
    );
    set_user_ui_scale(scale);
    placement
}

fn resolve_initial_placement(
    saved_position: Option<WindowPosition>,
    requested_scale: i32,
    canvas: ClientCanvas,
    primary_work_area: impl FnOnce() -> RECT,
    nearest_work_area: impl FnOnce(RECT) -> Option<RECT>,
    minimum_visible_extent: i32,
) -> (InitialWindowPlacement, i32) {
    let (width, height) = canvas.outer_size(requested_scale);
    let saved_window = saved_position.map(|position| window_rect(position, width, height));
    let work_area = saved_window
        .and_then(nearest_work_area)
        .unwrap_or_else(primary_work_area);
    if let Some(window) = saved_window
        && window_size_fits_rect(width, height, work_area)
        && window_has_usable_top_edge(window, work_area, minimum_visible_extent)
    {
        let position = WindowPosition::new(window.left, window.top);
        return ((position, WindowSize::new(width, height)), requested_scale);
    }

    let scale = fitted_user_scale(requested_scale, work_area, canvas);
    let (width, height) = canvas.outer_size(scale);
    let position = saved_position
        .map(|position| clamp_window_position_to_rect(position, width, height, work_area))
        .unwrap_or_else(|| centered_position_in_rect(width, height, work_area));

    ((position, WindowSize::new(width, height)), scale)
}

fn window_size_fits_rect(width: i32, height: i32, bounds: RECT) -> bool {
    let (available_width, available_height) = rect_size(bounds);
    width > 0 && height > 0 && width <= available_width && height <= available_height
}

pub(super) fn current_logical_window_size() -> WindowSize {
    let scale = user_ui_scale();
    WindowSize::new(
        scale_i32(WINDOW_WIDTH, scale),
        scale_i32(WINDOW_HEIGHT, scale),
    )
}

pub(super) fn update_user_scale_from_window(hwnd: HWND) -> bool {
    let Some(rect) = super::win32::client_rect(hwnd) else {
        return false;
    };
    let (width, height) = rect_size(rect);
    if width <= 0 || height <= 0 {
        return false;
    }

    set_user_ui_scale(main_client_canvas().scale_for_client(width, height))
}

pub(super) fn constrain_sizing_rect(hwnd: HWND, edge: usize, rect: &mut RECT) {
    let canvas = main_client_canvas();
    let limits = canvas.track_limits(work_area_rect(hwnd));
    constrain_rect_to_client_aspect(rect, edge.try_into().unwrap_or_default(), canvas, limits);
}

pub(super) fn apply_window_minmax_info(hwnd: HWND, info: &mut MINMAXINFO) {
    (info.ptMinTrackSize, info.ptMaxTrackSize) =
        main_client_canvas().track_limits(work_area_rect(hwnd));
}

fn centered_position_in_rect(width: i32, height: i32, screen: RECT) -> WindowPosition {
    WindowPosition::new(
        screen.left + ((screen.right - screen.left - width) / 2).max(0),
        screen.top + ((screen.bottom - screen.top - height) / 2).max(0),
    )
}

pub(super) fn dialog_position(parent: Option<HWND>, width: i32, height: i32) -> WindowPosition {
    if let Some(parent) = parent
        && let Some(rect) = native_window_rect(parent).filter(|&rect| valid_rect(rect))
    {
        let position = WindowPosition::new(
            rect.left + (rect.right - rect.left - width) / 2,
            rect.top + (rect.bottom - rect.top - height) / 2,
        );
        return clamp_window_position_to_rect(position, width, height, work_area_rect(parent));
    }

    centered_position_in_rect(width, height, primary_work_area_rect())
}

pub(super) fn clamp_window_position_to_rect(
    position: WindowPosition,
    width: i32,
    height: i32,
    bounds: RECT,
) -> WindowPosition {
    let max_x = bounds.right.saturating_sub(width);
    let max_y = bounds.bottom.saturating_sub(height);
    WindowPosition::new(
        position.x.clamp(bounds.left, max_x.max(bounds.left)),
        position.y.clamp(bounds.top, max_y.max(bounds.top)),
    )
}

pub(super) fn oversized_main_window_bounds(window: RECT, area: RECT) -> Option<RECT> {
    let (width, height) = rect_size(window);
    if width <= 0 || height <= 0 || window_size_fits_rect(width, height, area) {
        return None;
    }
    let max = main_client_canvas().maximum_outer_size(area);
    let position = WindowPosition::new(window.left, window.top);
    Some(window_rect(
        clamp_window_position_to_rect(position, max.x, max.y, area),
        max.x,
        max.y,
    ))
}

pub(super) fn visible_window_position(window: RECT, area: RECT) -> Option<WindowPosition> {
    window_has_usable_top_edge(window, area, px(MIN_VISIBLE_EDGE))
        .then_some(WindowPosition::new(window.left, window.top))
}

fn window_rect(position: WindowPosition, width: i32, height: i32) -> RECT {
    edges(
        position.x,
        position.y,
        position.x.saturating_add(width),
        position.y.saturating_add(height),
    )
}

fn window_has_usable_top_edge(window: RECT, work_area: RECT, minimum_extent: i32) -> bool {
    let (width, height) = rect_size(window);
    if width <= 0 || height <= 0 || minimum_extent <= 0 {
        return false;
    }

    let required_width = minimum_extent.min(width);
    let required_height = minimum_extent.min(height);
    visible_extent(window.left, window.right, work_area.left, work_area.right) >= required_width
        && window.top >= work_area.top
        && window.top.saturating_add(required_height) <= work_area.bottom
}

fn visible_extent(start: i32, end: i32, bounds_start: i32, bounds_end: i32) -> i32 {
    end.min(bounds_end)
        .saturating_sub(start.max(bounds_start))
        .max(0)
}

pub(super) fn primary_work_area_rect() -> RECT {
    let mut rect = RECT::default();
    if unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some((&mut rect as *mut RECT).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .is_ok()
        && valid_rect(rect)
    {
        return rect;
    }

    RECT {
        left: 0,
        top: 0,
        right: unsafe { GetSystemMetrics(SM_CXSCREEN) },
        bottom: unsafe { GetSystemMetrics(SM_CYSCREEN) },
    }
}

pub(super) fn work_area_rect(hwnd: HWND) -> RECT {
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    monitor_work_area(monitor).unwrap_or_else(primary_work_area_rect)
}

pub(super) struct DialogScale(i32);

impl DialogScale {
    pub(super) fn current() -> Self {
        Self(user_ui_scale())
    }

    pub(super) fn fit(&self, (width, height): (i32, i32), area: RECT) -> bool {
        let previous = user_ui_scale();
        let (nonclient_width, nonclient_height) = window_frame_size(super::dialog::STYLE);
        let canvas = ClientCanvas {
            width: system_px(width),
            height: system_px(height),
            nonclient_width,
            nonclient_height,
        };
        let fits = || {
            window_size_fits_rect(
                px(width) + nonclient_width,
                px(height) + nonclient_height,
                area,
            )
        };
        if !fits() {
            let scale = fitted_user_scale(user_ui_scale(), area, canvas);
            set_user_ui_scale(scale.min(user_ui_scale()));
            // 시스템 DPI와 사용자 배율의 반올림 뒤에도 실제 창이 한 픽셀 넘치지 않게 함
            while !fits() {
                if !set_user_ui_scale(user_ui_scale() - 1) {
                    break;
                }
            }
        }
        user_ui_scale() != previous
    }
}

impl Drop for DialogScale {
    fn drop(&mut self) {
        set_user_ui_scale(self.0);
    }
}

fn nearest_monitor_work_area_for_rect(rect: RECT) -> Option<RECT> {
    let monitor = unsafe { MonitorFromRect(&raw const rect, MONITOR_DEFAULTTONEAREST) };
    monitor_work_area(monitor)
}

fn monitor_work_area(monitor: HMONITOR) -> Option<RECT> {
    if monitor.is_invalid() {
        return None;
    }
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    (unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() && valid_rect(info.rcWork))
        .then_some(info.rcWork)
}

fn valid_rect(rect: RECT) -> bool {
    rect.right > rect.left && rect.bottom > rect.top
}

#[cfg(test)]
mod tests;
