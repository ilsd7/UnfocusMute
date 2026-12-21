use super::{MemoryBitmap, corner_color, corner_coverage, frame, inset, mix_colors, paint_pixels};
use crate::windows_app::ui::{prelude::*, theme};

mod shadow;

const DIAMETER: i32 = 16;

// Windows 기본 그림자의 5px 구간별 불투명도와 바깥쪽 경계
const SHADOW: [u32; 6] = [113, 84, 43, 14, 3, 0];
const SPREAD: i32 = (SHADOW.len() - 1) as i32;

fn shadow_alpha(radius: f32, x: i32, y: i32) -> u32 {
    let d = (-corner_coverage(radius, x - SPREAD, y - SPREAD)).max(0.0);
    let i = d as usize;
    if i >= SPREAD as usize {
        return 0;
    }
    SHADOW[i] - ((SHADOW[i] - SHADOW[i + 1]) as f32 * (d - i as f32)).round() as u32
}

fn rounded_region(rect: RECT, radius: f32) -> HRGN {
    let d = (radius * 2.0) as i32;
    // GDI의 둥근 영역은 오른쪽과 아래에서 한 픽셀씩 더 빠짐
    let (right, bottom) = (rect.right + 1, rect.bottom + 1);
    unsafe { CreateRoundRectRgn(rect.left, rect.top, right, bottom, d, d) }
}

fn region(rect: RECT, radius: f32, layered: bool) -> HRGN {
    if radius < 1.5 {
        return unsafe { CreateRectRgnIndirect(&rect) };
    }
    let empty = || unsafe { Owned::new(CreateRectRgn(0, 0, 0, 0)) };
    let (mut region, strip) = (empty(), empty());
    if region.is_invalid() || strip.is_invalid() {
        return rounded_region(rect, radius);
    }
    let side = radius.ceil() as i32;
    let mut x = side;
    for y in 0..=side {
        let previous = x;
        while x > 0 {
            let coverage = corner_coverage(radius, x - 1, y);
            if coverage <= 0.0 || (layered && coverage < 1.0) {
                break;
            }
            x -= 1;
        }
        if x == previous && y > 0 {
            continue;
        }
        let r = inset(rect, x, y);
        unsafe {
            if !SetRectRgn(*strip, r.left, r.top, r.right, r.bottom).as_bool()
                || CombineRgn(Some(*region), Some(*region), Some(*strip), RGN_OR).0 == 0
            {
                return rounded_region(rect, radius);
            }
        }
    }
    std::mem::take(&mut *region)
}

#[derive(Clone, Copy)]
pub(in super::super) enum Edge {
    Menu(fn(i32) -> i32),
    NativeCombo,
    Search,
    Plain,
}

impl Edge {
    fn has_system_shadow(self) -> bool {
        matches!(self, Self::Menu(_) | Self::NativeCombo)
    }

    fn radius(self, rect: RECT) -> f32 {
        let scale = match self {
            Self::Menu(scale) => scale,
            _ => px,
        };
        let (width, height) = rect_size(rect);
        scale(DIAMETER).min(width).min(height) as f32 * 0.5
    }

    fn paint_layer(self, image: &mut MemoryBitmap, rect: RECT, spread: i32) {
        let palette = theme::active_palette();
        let rim = match self {
            Self::Menu(_) => palette.panel,
            _ => palette.border,
        };
        let radius = self.radius(rect);
        let stride = image.stride();
        let pixels = image.pixels();
        let (w, h) = rect_size(rect);
        let (width, height) = (w + spread, h + spread);
        let side = radius.ceil() as i32 + spread;
        let span = side.min((width + 1) / 2);
        for y in 0..height {
            let start = (rect.top + y) as usize * stride + rect.left as usize;
            let row = &mut pixels[start..start + width as usize];
            let dy = y.min(height - y - 1);
            row.fill(if y >= h {
                SHADOW[(y - h) as usize] << 24
            } else {
                0
            });
            if dy >= side {
                for (pixel, alpha) in row[w as usize..].iter_mut().zip(SHADOW) {
                    *pixel = alpha << 24;
                }
                continue;
            }
            // 펼치는 동안 메뉴 안쪽으로 그림자가 비치지 않도록 외곽만 채움
            for x in 0..span {
                let shadow = if spread > 0 {
                    shadow_alpha(radius, x, dy)
                } else {
                    0
                };
                for col in [x, width - x - 1] {
                    let coverage = corner_coverage(radius, col.min(w - col - 1), y.min(h - y - 1));
                    if coverage >= 1.0 {
                        continue;
                    }
                    // UpdateLayeredWindow에 전달할 알파가 곱해진 색으로 합성
                    let ink = (coverage.max(0.0) * 255.0).round() as u32;
                    let alpha = ink + (shadow * (255 - ink) + 127) / 255;
                    let color = mix_colors(COLORREF(0), rim, ink, 255);
                    row[col as usize] = (alpha << 24) | dib_pixel(color);
                }
            }
        }
    }

    pub(in super::super) fn clip(self, hwnd: HWND, rect: RECT, redraw: bool) -> bool {
        if theme::high_contrast_is_enabled_or_unknown() {
            unsafe { SetWindowRgn(hwnd, None, redraw) != 0 }
        } else {
            let layered = !matches!(self, Self::Plain);
            win32::set_region(hwnd, region(rect, self.radius(rect), layered), redraw)
        }
    }

    pub(in super::super) fn paint(self, dc: HDC, rect: RECT, palette: &ThemePalette) {
        // 목록이 펼쳐질 때도 애니메이션의 임시 경계를 따라 가로선이 생기지 않도록 전체 크기 사용
        frame(dc, &rect, palette.border);
        if theme::high_contrast_is_enabled_or_unknown() {
            return;
        }
        let radius = self.radius(rect);
        let side = radius as i32;
        let outer = mix_colors(palette.panel, palette.page, 1, 2);
        let offset = |pos, reversed| if reversed { side - 1 - pos } else { pos };
        for left in [rect.left, rect.right - side] {
            for top in [rect.top, rect.bottom - side] {
                let corner = edges(left, top, left + side, top + side);
                paint_pixels(dc, corner, &|col, row| {
                    let x = offset(col, left != rect.left);
                    let y = offset(row, top != rect.top);
                    let coverage = corner_coverage(radius, x, y);
                    (coverage > 0.0 && coverage < 2.0).then(|| {
                        corner_color(coverage, 1.0, [outer, palette.border, palette.panel])
                    })
                });
            }
        }
    }
}

#[cfg(test)]
#[test]
fn rounded_edges_stay_symmetric_and_inside_the_clip() {
    let rect = edges(2, 3, px(120), px(80));
    let radius = Edge::Search.radius(rect);
    let native = unsafe { Owned::new(region(rect, radius, true)) };
    let plain = unsafe { Owned::new(region(rect, radius, false)) };
    let inside = |x, y| unsafe { PtInRegion(*native, x, y) }.as_bool();
    assert!(!inside(rect.left, rect.top) && inside(rect.left, rect.bottom / 2));
    let image = MemoryBitmap::for_test(rect.right, rect.bottom);
    let palette = theme::active_palette();
    super::fill(image.dc(), &rect, palette.panel);
    unsafe { SelectClipRgn(image.dc(), Some(*plain)) };
    Edge::Plain.paint(image.dc(), rect, &palette);
    let mut layer = MemoryBitmap::for_test(rect.right, rect.bottom);
    Edge::Search.paint_layer(&mut layer, rect, 0);
    let stride = layer.stride();
    let pixels = layer.pixels();
    let side = radius.ceil() as i32;
    let mut blended = false;
    for y in 0..side {
        for x in 0..side {
            let (left, right) = (rect.left + x, rect.right - x - 1);
            let (top, bottom) = (rect.top + y, rect.bottom - y - 1);
            let coverage = corner_coverage(radius, x, y);
            let alpha = pixels[top as usize * stride + left as usize] >> 24;
            assert_eq!(alpha > 0, coverage > 0.0 && coverage < 1.0);
            for (a, b) in [(left, top), (left, bottom), (right, top), (right, bottom)] {
                assert_eq!(inside(a, b), coverage >= 1.0);
                assert_eq!(pixels[b as usize * stride + a as usize] >> 24, alpha);
            }
            let color = image.pixel_at(right, top);
            assert_eq!(color, image.pixel_at(rect.left + y, rect.bottom - x - 1));
            blended |=
                (1..255).contains(&alpha) && color != palette.border && color != palette.panel;
        }
    }
    assert!(blended);
}

#[cfg(test)]
#[test]
fn shadow_rounds_off_before_the_diagonal_tip() {
    let end = px(90);
    let rect = edges(1, 1, end, end);
    let size = end + SPREAD;
    let mut image = MemoryBitmap::for_test(size, size);
    image.pixels().fill(u32::MAX);
    Edge::Menu(px).paint_layer(&mut image, rect, SPREAD);
    let pixels = image.pixels();
    let alpha = |x, y| pixels[(y * size + x) as usize] >> 24;
    for i in 0..SPREAD {
        assert_eq!(alpha(end + i, end / 2), SHADOW[i as usize]);
        assert_eq!(alpha(end / 2, end + i), SHADOW[i as usize]);
    }
    assert_eq!(alpha(end - 1, end / 2), 0);
    assert!(alpha(end - 1, end - 1) < SHADOW[1]);
    assert_eq!(alpha(end + 1, end + 1), 0);
}
