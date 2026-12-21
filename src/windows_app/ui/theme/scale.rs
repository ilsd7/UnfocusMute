use crate::windows_app::ui::geometry::{SCALE_BASE, scale_extent};
use std::cell::Cell;
use windows::Win32::UI::HiDpi::GetDpiForSystem;

const BASE_DPI: i32 = 96;
const MIN_USER_UI_SCALE: i32 = 250;
const MAX_USER_UI_SCALE: i32 = 10_000;

// 메인 창과 모달 대화상자가 같은 UI 스레드에서 배율을 공유
#[derive(Clone, Copy)]
struct Scale {
    system: i32,
    user: i32,
    effective: i32,
}

thread_local! {
    static SCALE: Cell<Scale> = {
        let system = dpi_scale();
        Cell::new(Scale { system, user: SCALE_BASE, effective: system })
    };
}

pub(in super::super) fn px(value: i32) -> i32 {
    scale_i32(value, SCALE.get().effective)
}

pub(in super::super) fn pixel_scale() -> f32 {
    SCALE.get().effective as f32 / SCALE_BASE as f32
}

pub(in super::super) fn logical_px_covering(value: i32) -> i32 {
    logical_extent_covering(value, SCALE.get().effective)
}

pub(in super::super) fn logical_span_covering(origin: i32, pixels: i32) -> i32 {
    logical_span_covering_at_scale(origin, pixels, SCALE.get().effective)
}

pub(in super::super) fn system_px(value: i32) -> i32 {
    scale_i32(value, SCALE.get().system)
}

pub(in super::super) fn set_user_ui_scale(scale: i32) -> bool {
    let user = scale.clamp(MIN_USER_UI_SCALE, MAX_USER_UI_SCALE);
    let previous = SCALE.get();
    if user == previous.user {
        return false;
    }
    let effective = scale_extent(previous.system, user, SCALE_BASE);
    SCALE.set(Scale {
        user,
        effective,
        ..previous
    });
    true
}

pub(in super::super) fn user_ui_scale() -> i32 {
    SCALE.get().user
}

pub(super) fn font_pixel_height(point_size: i32, scale: fn(i32) -> i32) -> i32 {
    -((point_size * scale(BASE_DPI).max(1) + 36) / 72)
}

fn logical_extent_covering(value: i32, scale: i32) -> i32 {
    // 배율을 적용해 반올림했을 때 목표 픽셀 수 이상이 되는 최소 논리 길이
    let units = (value.max(0) as u64 * SCALE_BASE as u64).saturating_sub((SCALE_BASE / 2) as u64);
    units.div_ceil(scale as u64).min(i32::MAX as u64) as i32
}

fn logical_span_covering_at_scale(origin: i32, pixels: i32, scale: i32) -> i32 {
    // 위치와 높이를 따로 변환하면 한 픽셀이 모자랄 수 있어 반올림한 시작점에 필요한 높이를 더함
    let end_px = scale_i32(origin, scale).saturating_add(pixels);
    (logical_extent_covering(end_px, scale) - origin).max(0)
}

fn dpi_scale() -> i32 {
    let dpi = unsafe { GetDpiForSystem() as i32 }.max(BASE_DPI);
    scale_extent(dpi, SCALE_BASE, BASE_DPI)
}

fn scale_i32(value: i32, scale: i32) -> i32 {
    let magnitude = i64::from(value.saturating_abs()) * i64::from(scale);
    let rounded = (magnitude + i64::from(SCALE_BASE / 2)) / i64::from(SCALE_BASE);
    rounded as i32 * value.signum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_device_extents_are_not_rounded_too_small() {
        for scale in [250, 750, 1000, 1250, 1500, 1750, 2500, 3105, 10_000] {
            for origin in [0, 50] {
                let start_px = scale_i32(origin, scale);
                for physical in 0..=512 {
                    let end = origin + logical_span_covering_at_scale(origin, physical, scale);
                    let minimum = start_px + physical;
                    assert!(scale_i32(end, scale) >= minimum);
                    if end > origin {
                        assert!(scale_i32(end - 1, scale) < minimum);
                    }
                }
            }
        }
    }
}
