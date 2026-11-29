use super::sizing::*;
use super::*;
use crate::windows_app::ui::geometry::point;
use windows::Win32::UI::WindowsAndMessaging::{
    WMSZ_BOTTOM, WMSZ_BOTTOMLEFT, WMSZ_BOTTOMRIGHT, WMSZ_LEFT, WMSZ_RIGHT, WMSZ_TOP, WMSZ_TOPLEFT,
    WMSZ_TOPRIGHT,
};

const CANVAS: ClientCanvas = ClientCanvas {
    width: 644,
    height: 551,
    nonclient_width: 16,
    nonclient_height: 39,
};

fn resized(mut rect: RECT, edge: u32) -> RECT {
    constrain_rect_to_client_aspect(
        &mut rect,
        edge,
        CANVAS,
        (point(660, 590), point(1304, 1141)),
    );
    rect
}

#[test]
fn taller_saved_layouts_reopen_at_their_original_zoom() {
    for scale in [1_000, 1_250, 1_500, 2_000] {
        let old_layout = WindowSize::new(scale_i32(660, scale), scale_i32(550, scale));
        assert_eq!(user_scale_for_logical_size(old_layout), scale);
    }
}

#[test]
fn a_large_window_fits_the_destination_monitor_after_a_move() {
    let small = edges(2560, 0, 3840, 720);
    let large = edges(0, 0, 2560, 1440);
    let window = edges(2400, 32, 4250, 1328);
    assert!(oversized_main_window_bounds(window, large).is_none());
    let fitted = oversized_main_window_bounds(window, small).unwrap();
    assert!(fitted.left >= small.left && fitted.right <= small.right);
    assert!(fitted.top >= small.top && fitted.bottom <= small.bottom);
    assert!(oversized_main_window_bounds(fitted, small).is_none());
}

#[test]
fn saved_secondary_monitor_drives_initial_scale_and_position() {
    let small = edges(0, 0, 800, 600);
    let secondary = edges(800, -160, 3360, 1280);
    let saved = WindowPosition::new(1000, 0);
    let requested = 1500;
    let (width, height) = CANVAS.outer_size(requested);
    assert!(fitted_user_scale(requested, small, CANVAS) < requested);
    let actual = resolve_initial_placement(
        Some(saved),
        requested,
        CANVAS,
        || panic!("primary queried despite saved monitor"),
        |rect| {
            assert_eq!(rect, window_rect(saved, width, height));
            Some(secondary)
        },
        80,
    );
    assert_eq!(actual, ((saved, WindowSize::new(width, height)), requested));
}

#[test]
fn saved_placement_keeps_a_visible_caption_and_recovers_a_missing_one() {
    let desktop = edges(0, 0, 1920, 1040);
    let small = edges(0, 0, 1280, 720);
    let taskbar = edges(0, 48, 1920, 1040);
    let offset = edges(100, 40, 1300, 740);
    let pos = WindowPosition::new;
    for (saved, primary, nearest, expected) in [
        (pos(1840, 100), desktop, None, pos(1840, 100)),
        (pos(-580, -510), desktop, None, pos(0, 0)),
        (pos(2500, 900), desktop, Some(small), pos(620, 130)),
        (pos(5000, 2000), offset, None, pos(640, 150)),
        (pos(100, 0), taskbar, None, pos(100, 48)),
    ] {
        let actual = resolve_initial_placement(
            Some(saved),
            DEFAULT_USER_UI_SCALE,
            CANVAS,
            || primary,
            |_| nearest,
            80,
        );
        assert_eq!(
            actual,
            ((expected, WindowSize::new(660, 590)), DEFAULT_USER_UI_SCALE)
        );
    }
}

#[test]
fn visibility_requires_positive_dimensions_and_a_reachable_caption() {
    let area = edges(0, 0, 1920, 1040);
    for (width, height) in [(0, WINDOW_HEIGHT), (WINDOW_WIDTH, 0)] {
        let rect = window_rect(WindowPosition::new(10, 10), width, height);
        assert!(visible_window_position(rect, area).is_none());
    }
    for (start, end, visible) in [(20, 120, 80), (-20, 40, 40), (120, 180, 0)] {
        assert_eq!(visible_extent(start, end, 0, 100), visible);
    }
    let corner = window_rect(WindowPosition::new(-580, -510), 660, 590);
    assert_eq!(
        visible_extent(corner.left, corner.right, area.left, area.right),
        80
    );
    assert_eq!(
        visible_extent(corner.top, corner.bottom, area.top, area.bottom),
        80
    );
    assert!(!window_has_usable_top_edge(corner, area, 80));
    let caption = window_rect(WindowPosition::new(1840, 100), 660, 590);
    assert!(window_has_usable_top_edge(caption, area, 80));
}

#[test]
fn modal_position_stays_in_the_work_area_even_when_the_modal_is_oversized() {
    let area = edges(100, 50, 1100, 750);
    let pos = WindowPosition::new;
    for (original, width, height, area, expected) in [
        (pos(950, 680), 400, 300, area, pos(700, 450)),
        (pos(-200, -100), 400, 300, area, pos(100, 50)),
        (
            pos(-900, 100),
            1400,
            900,
            edges(-1200, 20, 0, 820),
            pos(-1200, 20),
        ),
    ] {
        assert_eq!(
            clamp_window_position_to_rect(original, width, height, area),
            expected
        );
    }
}

#[test]
fn resizing_preserves_client_aspect_and_the_opposite_edges() {
    let corner = edges(100, 100, 910, 900);
    let side = edges(20, 30, 1000, 730);
    for (edge, before, right_fixed, bottom_fixed) in [
        (WMSZ_BOTTOMRIGHT, corner, false, false),
        (WMSZ_TOPLEFT, corner, true, true),
        (WMSZ_BOTTOMLEFT, corner, true, false),
        (WMSZ_TOPRIGHT, corner, false, true),
        (WMSZ_LEFT, side, true, false),
        (WMSZ_RIGHT, side, false, false),
        (WMSZ_TOP, side, false, true),
        (WMSZ_BOTTOM, side, false, false),
    ] {
        let after = resized(before, edge);
        let fixed = |r: RECT| {
            (
                if right_fixed { r.right } else { r.left },
                if bottom_fixed { r.bottom } else { r.top },
            )
        };
        assert_eq!(fixed(after), fixed(before));
        let (w, h) = rect_size(after);
        let error = (w - CANVAS.nonclient_width) * CANVAS.height
            - (h - CANVAS.nonclient_height) * CANVAS.width;
        assert!(error.abs() <= CANVAS.width);
    }
}

#[test]
fn corner_resize_grows_monotonically_across_the_old_driver_boundary() {
    let first = resized(edges(0, 0, 668, 615), WMSZ_BOTTOMRIGHT);
    let second = resized(edges(0, 0, 669, 616), WMSZ_BOTTOMRIGHT);
    assert!(second.right >= first.right && second.bottom >= first.bottom);
}

#[test]
fn default_outer_size_is_preserved_when_client_area_becomes_the_scale_basis() {
    assert_eq!(
        main_client_canvas().outer_size(DEFAULT_USER_UI_SCALE),
        (system_px(WINDOW_WIDTH), system_px(WINDOW_HEIGHT))
    );
}
