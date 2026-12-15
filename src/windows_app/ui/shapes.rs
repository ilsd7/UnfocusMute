use super::prelude::*;
use super::{geometry::point, win32::SelectedGdiObject};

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

pub(super) fn fill_rounded(dc: HDC, rect: RECT, diameter: i32, color: COLORREF) {
    with_dc_brush(dc, color, |brush| {
        let _brush = SelectedGdiObject::select(dc, brush.into());
        let _pen = SelectedGdiObject::select(dc, unsafe { GetStockObject(NULL_PEN) });
        round_rect(dc, rect, diameter);
    });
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

pub(super) fn frame(dc: HDC, rect: &RECT, color: COLORREF) {
    with_dc_brush(dc, color, |brush| unsafe {
        FrameRect(dc, rect, brush);
    });
}

pub(super) fn menu_selection_vertical_inset() -> i32 {
    px(2).max(1)
}

pub(super) fn menu_selection(dc: HDC, row: RECT, palette: &super::theme::ThemePalette) {
    let highlight = super::geometry::inset(row, px(3), menu_selection_vertical_inset());
    rounded(
        dc,
        highlight,
        px(8),
        palette.button_pressed,
        palette.button_pressed,
        PS_SOLID,
    );
}

fn with_pen(dc: HDC, color: COLORREF, style: PEN_STYLE, width: i32, paint: impl FnOnce()) {
    if style == PS_SOLID && width == 1 {
        let _pen = SelectedGdiObject::select(dc, unsafe { GetStockObject(DC_PEN) });
        let previous = unsafe { SetDCPenColor(dc, color) };
        paint();
        unsafe { SetDCPenColor(dc, previous) };
        return;
    }
    let pen = unsafe { Owned::new(CreatePen(style, width, color)) };
    let _selected = SelectedGdiObject::select(dc, (*pen).into());
    paint();
}

pub(super) fn rounded(
    dc: HDC,
    rect: RECT,
    diameter: i32,
    fill: COLORREF,
    border: COLORREF,
    style: PEN_STYLE,
) {
    with_dc_brush(dc, fill, |brush| {
        let _brush = SelectedGdiObject::select(dc, brush.into());
        with_pen(dc, border, style, px(1).max(1), || {
            round_rect(dc, rect, diameter)
        });
    });
}

fn round_rect(dc: HDC, r: RECT, diameter: i32) {
    unsafe {
        let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, diameter, diameter);
    }
}

pub(super) fn triangle(dc: HDC, points: [POINT; 3], color: COLORREF, pen_width: i32) {
    with_dc_brush(dc, color, |brush| {
        let _brush = SelectedGdiObject::select(dc, brush.into());
        with_pen(dc, color, PS_SOLID, pen_width, || unsafe {
            let _ = Polygon(dc, &points);
        });
    });
}

pub(super) fn disclosure_chevron(dc: HDC, center: POINT, expanded: bool, color: COLORREF) {
    scaled_chevron(dc, center, expanded, color, px);
}

pub(super) fn compact_chevron_height() -> i32 {
    px(4).max(3)
}

pub(super) fn compact_chevron(dc: HDC, center: POINT, expanded: bool, color: COLORREF) {
    // GDI 선의 이음새가 방향에 따라 1px 달라지므로 같은 가로 획을 위아래로 뒤집음
    let height = compact_chevron_height();
    let radius = px(1).max(1);
    let top = center.y - height / 2;
    with_dc_brush(dc, color, |brush| {
        for row in 0..height {
            let offset = if expanded { row } else { height - 1 - row };
            let inner = (offset - radius).max(0);
            let outer = (offset + radius).min(height - 1);
            let y = top + row;
            for (left, right) in [(-outer, -inner), (inner, outer)] {
                let span = edges(center.x + left, y, center.x + right + 1, y + 1);
                unsafe { FillRect(dc, &span, brush) };
            }
        }
    });
}

pub(super) fn scaled_chevron(
    dc: HDC,
    center: POINT,
    expanded: bool,
    color: COLORREF,
    scale: impl Fn(i32) -> i32,
) {
    let POINT { x, y } = center;
    let width = scale(4).max(2);
    let height = scale(2).max(1) * if expanded { -1 } else { 1 };
    with_pen(dc, color, PS_SOLID, scale(2).max(1), || unsafe {
        let _ = Polyline(
            dc,
            &[
                point(x - width, y - height),
                point(x, y + height),
                point(x + width, y - height),
            ],
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_app::ui::{geometry::edges, memory_bitmap::MemoryBitmap};

    #[test]
    fn adjacent_shapes_keep_their_colors_on_a_shared_dc() {
        let surface = MemoryBitmap::for_test(32, 16);
        let dc = surface.dc();
        let original = COLORREF(0x306090);
        let page = COLORREF(0x221100);
        let panel = COLORREF(0x5588aa);
        unsafe {
            SetDCBrushColor(dc, original);
            SetDCPenColor(dc, original);
        }

        fill(dc, &edges(0, 0, 32, 16), page);
        rounded(dc, edges(16, 0, 32, 16), 4, panel, panel, PS_SOLID);

        assert_eq!(surface.pixel_at(8, 8), page);
        assert_eq!(surface.pixel_at(24, 8), panel);
        assert_eq!(unsafe { GetDCBrushColor(dc) }, original);
        assert_eq!(unsafe { GetDCPenColor(dc) }, original);
    }
}
