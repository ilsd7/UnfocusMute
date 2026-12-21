use super::memory_bitmap::MemoryBitmap;
use super::prelude::*;
use super::{drawing::centered_pixel_span, geometry::inset, theme::mix_colors};

pub(super) mod popup;

fn with_dc_brush(dc: HDC, color: COLORREF, paint: impl FnOnce(HBRUSH)) {
    unsafe {
        let previous = SetDCBrushColor(dc, color);
        paint(HBRUSH(GetStockObject(DC_BRUSH).0));
        SetDCBrushColor(dc, previous);
    }
}

pub(super) fn fill(dc: HDC, rect: &RECT, color: COLORREF) {
    with_dc_brush(dc, color, |brush| unsafe {
        FillRect(dc, rect, brush);
    });
}

pub(super) fn panel(dc: HDC, rect: RECT, palette: &ThemePalette) {
    let border = Some(palette.panel_border);
    smooth_rounded(dc, rect, px(20), palette.page, palette.panel, border);
}

pub(super) fn control_frame(
    dc: HDC,
    rect: RECT,
    background: COLORREF,
    color: COLORREF,
    border: COLORREF,
) {
    smooth_rounded(dc, rect, px(12), background, color, Some(border));
}

pub(super) fn smooth_rounded(
    dc: HDC,
    rect: RECT,
    diameter: i32,
    background: COLORREF,
    color: COLORREF,
    border: Option<COLORREF>,
) {
    if border.is_none() && background == color {
        fill(dc, &rect, color);
        return;
    }
    let (width, height) = rect_size(rect);
    let diameter = diameter.min(width).min(height);
    let stroke = if let Some(border) = border {
        fill(dc, &rect, border);
        super::theme::pixel_scale().max(1.0)
    } else {
        0.0
    };
    let border = border.unwrap_or(color);
    let whole = stroke as i32;
    let inside = inset(rect, whole, whole);
    fill(dc, &inside, color);
    // 150%처럼 두께가 픽셀 사이에 걸리면 안쪽 한 줄만 채움색과 혼합
    let fraction = stroke - whole as f32;
    if fraction > 0.0 {
        frame(dc, &inside, edge_color(color, border, fraction));
    }

    let side = diameter / 2;
    let radius = diameter as f32 / 2.0;
    let Some(mut corner) = MemoryBitmap::scratch(dc, side, side) else {
        return;
    };
    let stride = corner.stride();
    let pixels = corner.pixels();
    for y in 0..side {
        for x in 0..side {
            let coverage = corner_coverage(radius, x, y);
            let edge = corner_color(coverage, stroke, [background, border, color]);
            pixels[y as usize * stride + x as usize] = dib_pixel(edge);
        }
    }
    // 한 모서리를 상하·좌우로 뒤집어 네 곳에 복사
    for (x, w) in [(rect.left, side), (rect.right - 1, -side)] {
        for (y, h) in [(rect.top, side), (rect.bottom - 1, -side)] {
            unsafe {
                let _ = StretchBlt(dc, x, y, w, h, Some(corner.dc()), 0, 0, side, side, SRCCOPY);
            }
        }
    }
    corner.recycle();
}

fn corner_coverage(radius: f32, x: i32, y: i32) -> f32 {
    let dx = (radius - x as f32 - 0.5).max(0.0);
    let dy = (radius - y as f32 - 0.5).max(0.0);
    radius + 0.5 - (dx * dx + dy * dy).sqrt()
}

fn corner_color(coverage: f32, stroke: f32, [bg, rim, face]: [COLORREF; 3]) -> COLORREF {
    if coverage < 1.0 {
        edge_color(bg, rim, coverage)
    } else {
        edge_color(rim, face, coverage - stroke)
    }
}

fn edge_color(background: COLORREF, ink: COLORREF, coverage: f32) -> COLORREF {
    mix_colors(
        background,
        ink,
        (coverage.clamp(0.0, 1.0) * 255.0).round() as u32,
        255,
    )
}

// 오른쪽 또는 아래쪽 끝을 고정하고 1px 선의 소수 부분만 배경과 혼합
pub(super) fn divider(dc: HDC, from: POINT, to: POINT, bg: COLORREF, ink: COLORREF) {
    let band = |a, b| {
        if from.x == to.x {
            edges(from.x - b, from.y, from.x - a, to.y)
        } else {
            edges(from.x, from.y - b, to.x, from.y - a)
        }
    };
    let stroke = super::theme::pixel_scale().max(1.0);
    let whole = stroke as i32;
    fill(dc, &band(0, whole), ink);
    if stroke.fract() > 0.0 {
        fill(
            dc,
            &band(whole, whole + 1),
            edge_color(bg, ink, stroke.fract()),
        );
    }
}

pub(super) fn focus_underline(dc: HDC, content: RECT, color: COLORREF, thickness: i32) {
    let bottom = content.bottom - px(1);
    let line = edges(
        content.left,
        bottom - px(thickness).max(1),
        content.right,
        bottom,
    );
    fill(dc, &line, color);
}

fn frame(dc: HDC, rect: &RECT, color: COLORREF) {
    with_dc_brush(dc, color, |brush| unsafe {
        FrameRect(dc, rect, brush);
    });
}

pub(super) fn menu_selection_vertical_inset(scale: fn(i32) -> i32) -> i32 {
    scale(2).max(1)
}

pub(super) fn menu_selection(dc: HDC, row: RECT, palette: &ThemePalette, scale: fn(i32) -> i32) {
    let highlight = inset(row, scale(3), menu_selection_vertical_inset(scale));
    smooth_rounded(
        dc,
        highlight,
        scale(8),
        palette.panel,
        palette.menu_selection,
        None,
    );
}

pub(super) fn play_pause(dc: HDC, slot: RECT, paused: bool, bg: COLORREF, ink: COLORREF) -> RECT {
    let (w, h) = (px(8).max(5), px(10).max(6));
    let (left, right) = centered_pixel_span(slot.left + slot.right - 1, w);
    let (top, bottom) = centered_pixel_span(pixel_center_y_twice(slot), h);
    if paused {
        let slope = 2.0 * w as f32 / h as f32;
        let normal = (1.0 + slope * slope).sqrt();
        paint_pixels(dc, edges(left, top, right, bottom), &|x, y| {
            let dy = (2 * y + 1 - h).abs() as f32 * 0.5;
            let coverage = 0.5 + ((w - x) as f32 - 0.5 - slope * dy) / normal;
            Some(edge_color(bg, ink, coverage))
        });
    } else {
        // 두 막대의 폭을 같게 하고 나머지 1px은 가운데 간격에 포함
        let bar = (w - w / 4) / 2;
        for x in [left, right - bar] {
            fill(dc, &edges(x, top, x + bar, bottom), ink);
        }
    }
    edges(left, slot.top, right, slot.bottom)
}

pub(super) fn arrow_width() -> i32 {
    px(10).max(7)
}

pub(super) fn chevron(dc: HDC, area: RECT, width: i32, up: bool, bg: COLORREF, ink: COLORREF) {
    let (left, right) = centered_pixel_span(area.left + area.right - 1, width);
    let rect = edges(left, area.top, right, area.bottom);
    // 폭과 획을 따로 반올림하면 배율 경계에서 꺾쇠가 갑자기 굵어짐
    let stroke = width as f32 / 5.0;
    draw_mark(dc, rect, [2.0 * stroke; 2], stroke, up, bg, ink);
}

pub(super) const CHECK_SIZE: i32 = 13;

pub(super) fn check(dc: HDC, rect: RECT, bg: COLORREF, ink: COLORREF) {
    let unit = (rect.right - rect.left) as f32 / CHECK_SIZE as f32;
    let arms = [2.5 * unit, 5.0 * unit];
    draw_mark(dc, rect, arms, 1.4 * unit, false, bg, ink);
}

fn draw_mark(
    dc: HDC,
    rect: RECT,
    [left, right]: [f32; 2],
    stroke: f32,
    up: bool,
    bg: COLORREF,
    ink: COLORREF,
) {
    let (width, height) = rect_size(rect);
    let rise = left.max(right);
    let tip_x = (width as f32 + left - right) * 0.5;
    let tip_y = (height as f32 + rise) * 0.5;
    let margin = ((height as f32 - rise - stroke) * 0.5).max(0.0) as i32;
    let rows = height - 2 * margin;
    let bounds = inset(rect, 0, margin);
    // 두 대각선 중 가까운 선분까지의 거리로 획과 양 끝을 부드럽게 그림
    paint_pixels(dc, bounds, &|col, row| {
        let row = if up { rows - 1 - row } else { row };
        let y = (row + margin) as f32 + 0.5 - tip_y;
        let x = col as f32 + 0.5 - tip_x;
        let length = if x < 0.0 { left } else { right };
        let t = ((x.abs() - y) * 0.5).clamp(0.0, length);
        let dx = x.abs() - t;
        let dy = y + t;
        let coverage = (stroke + 1.0) * 0.5 - (dx * dx + dy * dy).sqrt();
        (coverage > 0.0).then(|| edge_color(bg, ink, coverage))
    });
}

fn paint_pixels(dc: HDC, bounds: RECT, color: &dyn Fn(i32, i32) -> Option<COLORREF>) {
    let (w, h) = rect_size(bounds);
    let Some(mut buf) = MemoryBitmap::scratch(dc, w, h) else {
        return;
    };
    let (x0, y0) = (bounds.left, bounds.top);
    if unsafe { BitBlt(buf.dc(), 0, 0, w, h, Some(dc), x0, y0, SRCCOPY) }.is_err() {
        return;
    }
    let stride = buf.stride();
    let pixels = buf.pixels();
    for y in 0..h {
        for x in 0..w {
            if let Some(value) = color(x, y) {
                pixels[y as usize * stride + x as usize] = dib_pixel(value);
            }
        }
    }
    let _ = buf.copy_to(dc, bounds);
    buf.recycle();
}

#[cfg(test)]
mod tests {
    use super::super::theme;
    use super::*;

    #[test]
    fn frame_corners_blend_both_edges_symmetrically() {
        let side = px(24);
        let surface = MemoryBitmap::for_test(side, side);
        let (bg, border, face) = (COLORREF(0), COLORREF(0xff), COLORREF(0xffff));
        let brush = unsafe { GetDCBrushColor(surface.dc()) };
        control_frame(surface.dc(), edges(0, 0, side, side), bg, face, border);
        assert_eq!(unsafe { GetDCBrushColor(surface.dc()) }, brush);
        let mut outer = false;
        let mut inner = false;
        for y in 0..side / 2 {
            for x in 0..side / 2 {
                let color = surface.pixel_at(x, y);
                assert_eq!(color, surface.pixel_at(side - 1 - x, y));
                assert_eq!(color, surface.pixel_at(x, side - 1 - y));
                outer |= (bg.0 + 1..border.0).contains(&color.0);
                inner |= (border.0 + 1..face.0).contains(&color.0);
            }
        }
        assert!(outer && inner);
    }

    #[test]
    fn play_and_pause_stay_centered_in_even_and_odd_slots() {
        let original = theme::user_ui_scale();
        theme::set_user_ui_scale(1500);
        let (bg, ink) = (COLORREF(0), COLORREF(0xffffff));
        for height in [px(28), px(28) + 1] {
            let rect = edges(0, 0, px(14), height);
            let mut image = MemoryBitmap::for_test(rect.right, height);
            let width = image.stride();
            let (top, end) = centered_pixel_span(pixel_center_y_twice(rect), px(10).max(6));
            for paused in [false, true] {
                fill(image.dc(), &rect, bg);
                play_pause(image.dc(), rect, paused, bg, ink);
                let rows = &image.pixels()[top as usize * width..end as usize * width];
                assert!(rows[..width].iter().any(|&p| p != bg.0));
                assert!(rows.chunks_exact(width).eq(rows.rchunks_exact(width)));
                if !paused {
                    assert!(rows.iter().all(|&p| p == bg.0 || p == ink.0));
                }
            }
        }
        theme::set_user_ui_scale(original);
    }
}
