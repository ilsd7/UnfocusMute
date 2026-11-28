use crate::windows_app::ui::geometry::{SCALE_BASE, scale_extent};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use windows::Win32::UI::HiDpi::GetDpiForSystem;

const BASE_DPI: i32 = 96;
const MIN_USER_UI_SCALE: i32 = 250;
const MAX_USER_UI_SCALE: i32 = 10_000;

static SYSTEM_UI_SCALE: OnceLock<i32> = OnceLock::new();
// 상위 32비트는 사용자 배율, 하위 32비트는 시스템 DPI까지 반영한 배율
// 하위 값 0은 시스템 배율을 그대로 쓴다는 뜻. DPI 조회는 배율이 필요할 때까지 미룸
static UI_SCALE: AtomicU64 = AtomicU64::new((SCALE_BASE as u64) << 32);

pub(in crate::windows_app::ui) fn px(value: i32) -> i32 {
    scale_i32(value, ui_scale())
}

pub(in crate::windows_app::ui) fn logical_px_covering(value: i32) -> i32 {
    logical_extent_covering(value, ui_scale())
}

pub(in crate::windows_app::ui) fn logical_span_covering(origin: i32, pixels: i32) -> i32 {
    logical_span_covering_at_scale(origin, pixels, ui_scale())
}

pub(in crate::windows_app::ui) fn system_px(value: i32) -> i32 {
    scale_i32(value, system_ui_scale())
}

pub(in crate::windows_app::ui) fn set_user_ui_scale(scale: i32) -> bool {
    let scale = scale.clamp(MIN_USER_UI_SCALE, MAX_USER_UI_SCALE);
    if user_ui_scale() == scale {
        return false;
    }
    let effective = scale_extent(system_ui_scale(), scale, SCALE_BASE);
    let next = ((scale as u64) << 32) | effective as u64;
    (UI_SCALE.swap(next, Ordering::Relaxed) >> 32) as i32 != scale
}

pub(in crate::windows_app::ui) fn user_ui_scale() -> i32 {
    (UI_SCALE.load(Ordering::Relaxed) >> 32) as i32
}

fn effective_ui_dpi() -> i32 {
    scale_i32(BASE_DPI, ui_scale()).max(1)
}

pub(in crate::windows_app::ui) fn ui_dpi() -> u32 {
    effective_ui_dpi() as u32
}

pub(super) fn font_pixel_height(point_size: i32) -> i32 {
    -((point_size * effective_ui_dpi() + 36) / 72)
}

fn ui_scale() -> i32 {
    match UI_SCALE.load(Ordering::Relaxed) as i32 {
        0 => system_ui_scale(),
        scale => scale,
    }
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

fn system_ui_scale() -> i32 {
    *SYSTEM_UI_SCALE.get_or_init(dpi_scale)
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
