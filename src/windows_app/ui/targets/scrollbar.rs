use super::super::{
    geometry::{pixel_bounds, position_pixels, span_at_center},
    prelude::*,
    shapes,
    theme::{high_contrast_is_enabled_or_unknown, mix_colors, system_px},
};
use std::cell::Cell;

#[derive(Default)]
pub(in super::super) struct Scrollbar {
    surface: Cell<HWND>,
    bounds: Cell<Option<RECT>>,
    hovered: Cell<bool>,
    pressed: Cell<bool>,
}

impl Scrollbar {
    pub(in super::super) fn attach(&self, parent: ControlParent, list: HWND) -> Result<()> {
        // SS_NOTIFY 없는 STATIC은 마우스 입력을 아래의 기본 스크롤바로 통과시킴
        let surface = parent.create(
            win32::LABEL,
            "",
            SS_OWNERDRAW_STYLE,
            [0; 4],
            ID_TARGET_SCROLLBAR,
        )?;
        win32::show_control(surface, false);
        self.surface.set(surface);
        self.layout(list);
        Ok(())
    }

    fn layout(&self, list: HWND) {
        let surface = self.surface.get();
        let bounds = track_bounds(list);
        if self.bounds.get() == bounds {
            return;
        }
        if let Some(rect) = bounds {
            let moved =
                position_pixels(surface, pixel_bounds(rect), Some(HWND_TOP), SWP_SHOWWINDOW);
            if moved.is_err() {
                return;
            }
        } else {
            self.hovered.set(false);
            self.pressed.set(false);
            win32::show_control(surface, false);
        }
        self.bounds.set(bounds);
    }

    fn redraw_now(&self) {
        win32::redraw(self.surface.get(), None, RDW_INVALIDATE | RDW_UPDATENOW);
    }

    pub(super) fn press(&self, down: bool) {
        if self.bounds.get().is_some() && self.pressed.replace(down) != down {
            self.redraw_now();
        }
    }

    pub(super) fn after_message(&self, list: HWND, message: u32, wp: WPARAM) {
        if self.surface.get().is_invalid() {
            return;
        }
        match message {
            WM_NCDESTROY => {
                self.surface.set(HWND::default());
                self.bounds.set(None);
                return;
            }
            WM_WINDOWPOSCHANGED | WM_SIZE | WM_THEMECHANGED | WM_NCPAINT | WM_PAINT => {
                self.layout(list)
            }
            WM_NCMOUSEMOVE if wp.0 == HTVSCROLL as usize && !self.hovered.get() => {
                self.hovered
                    .set(win32::track_mouse_leave(list, TME_NONCLIENT | TME_LEAVE));
            }
            WM_NCMOUSELEAVE => self.hovered.set(false),
            WM_VSCROLL | LB_SETTOPINDEX | WM_NCLBUTTONUP => {}
            _ => return,
        }
        if self.bounds.get().is_some() {
            if message == WM_VSCROLL && self.pressed.get() {
                self.redraw_now();
            } else {
                win32::invalidate_control(self.surface.get());
            }
        }
    }

    pub(in super::super) fn draw(&self, list: HWND, draw: &DRAWITEMSTRUCT, palette: &ThemePalette) {
        let track = draw.rcItem;
        shapes::fill(draw.hDC, &track, palette.panel);
        let Some((top, bottom, arrow)) = thumb_geometry(list, track) else {
            return;
        };
        let hot = self.hovered.get() || self.pressed.get();
        // 창을 키워도 기본 스크롤바의 너비는 시스템 배율을 따름
        let track_width = track.right - track.left;
        let (left, width) = span_at_center(
            track.left + track.right,
            system_px(if hot { 5 } else { 3 }).clamp(1, (track_width / 2).max(1)),
        );
        let color = if self.pressed.get() {
            palette.scrollbar_pressed
        } else if hot {
            palette.scrollbar_hover
        } else {
            palette.scrollbar_thumb
        };
        let thumb = edges(left, top, left + width, bottom);
        draw_thumb(draw.hDC, thumb, color, palette.panel);
        if hot && arrow.min(track_width) >= system_px(10) {
            let x = (track.left + track.right) / 2;
            for (y, up) in [
                (track.top + arrow / 2, true),
                (track.bottom - (arrow + 1) / 2, false),
            ] {
                let ink = palette.scrollbar_hover;
                shapes::scaled_chevron(draw.hDC, point(x, y), up, ink, system_px);
            }
        }
    }
}

fn draw_thumb(dc: HDC, rect: RECT, color: COLORREF, background: COLORREF) {
    shapes::fill(dc, &rect, color);
    // 가느다란 손잡이의 끝이 한 픽셀로 뾰족해지지 않도록 모서리만 부드럽게 그림
    let (width, height) = rect_size(rect);
    let diameter = width.min(height);
    let radius = diameter as f32 / 2.0;
    for y in 0..diameter / 2 {
        let dy = radius - y as f32 - 0.5;
        for x in 0..diameter / 2 {
            let dx = radius - x as f32 - 0.5;
            let coverage = (radius + 0.5 - (dx * dx + dy * dy).sqrt()).max(0.0);
            if coverage >= 1.0 {
                break;
            }
            let edge = mix_colors(background, color, (coverage * 255.0).round() as u32, 255);
            for col in [rect.left + x, rect.right - 1 - x] {
                for row in [rect.top + y, rect.bottom - 1 - y] {
                    unsafe {
                        let _ = SetPixelV(dc, col, row, edge);
                    }
                }
            }
        }
    }
}

fn track_bounds(list: HWND) -> Option<RECT> {
    if high_contrast_is_enabled_or_unknown()
        || unsafe { GetWindowLongPtrW(list, GWL_STYLE) } as u32 & WS_VSCROLL.0 == 0
    {
        return None;
    }
    let parent = unsafe { GetParent(list) }.ok()?;
    let area = win32::control_rect_in_parent(parent, list)?;
    let client = win32::client_rect(list)?;
    let left = area.left + client.right;
    (area.right > left && client.bottom > 0)
        .then(|| edges(left, area.top, area.right, area.top + client.bottom))
}

fn thumb_geometry(hwnd: HWND, track: RECT) -> Option<(i32, i32, i32)> {
    let (width, height) = rect_size(track);
    if width <= 0 || height <= 0 {
        return None;
    }
    unsafe {
        let mut info = SCROLLBARINFO {
            cbSize: size_of::<SCROLLBARINFO>() as u32,
            ..Default::default()
        };
        if GetScrollBarInfo(hwnd, OBJID_VSCROLL, &mut info).is_ok()
            && info.xyThumbBottom > info.xyThumbTop
            && info.xyThumbTop >= 0
            && info.xyThumbBottom <= height
        {
            return Some((
                track.top + info.xyThumbTop,
                track.top + info.xyThumbBottom,
                info.dxyLineButton,
            ));
        }
        // 처음 그릴 때는 스크롤 범위만 있고 손잡이 위치는 아직 없을 수 있음
        let mut scroll = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as u32,
            fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
            ..Default::default()
        };
        GetScrollInfo(hwnd, SB_VERT, &mut scroll).ok()?;
        let range = i64::from(scroll.nMax) - i64::from(scroll.nMin) + 1;
        let page = i64::from(scroll.nPage).max(1);
        let usable = i64::from(height - 2 * width);
        if range <= page || usable <= 0 {
            return None;
        }
        let thumb = (usable * page / range).clamp(i64::from(system_px(8)).min(usable), usable);
        let position = (i64::from(scroll.nPos) - i64::from(scroll.nMin)).clamp(0, range - page);
        let start = track.top + width + (position * (usable - thumb) / (range - page)) as i32;
        Some((start, start + thumb as i32, width))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::TestList;
    use super::*;
    use crate::windows_app::ui::{
        drawing::test_draw, geometry::move_pixels, memory_bitmap::MemoryBitmap,
        theme::ResolvedTheme,
    };

    #[test]
    fn thumb_caps_are_smooth_and_symmetric_inside_the_native_bounds() {
        let bitmap = MemoryBitmap::for_test(20, 40);
        let palette = ResolvedTheme::Dark.palette();
        let bg = palette.panel;
        let ink = palette.scrollbar_thumb;
        for width in 3..=17 {
            let rect = edges(1, 1, 1 + width, 39);
            shapes::fill(bitmap.dc(), &edges(0, 0, 20, 40), bg);
            draw_thumb(bitmap.dc(), rect, ink, bg);
            let mut softened = false;
            for x in 0..=width + 1 {
                let pixel = bitmap.pixel_at(x, 1);
                assert_eq!(pixel, bitmap.pixel_at(width + 1 - x, 1));
                assert_eq!(pixel, bitmap.pixel_at(x, 38));
                assert_eq!(bitmap.pixel_at(x, 0), bg);
                assert_eq!(bitmap.pixel_at(x, 39), bg);
                softened |= pixel != bg && pixel != ink;
            }
            assert!(softened, "width {width}");
        }
    }

    fn scrolling_list() -> TestList {
        let fixture = TestList::hidden(crate::fixtures::config(&["music.exe"]), [300, 206]);
        let bar = &fixture.state.target_view.scrollbar;
        bar.attach(fixture.window.controls, fixture.list).unwrap();
        fixture.send(WM_PAINT, 0, 0);
        assert!(bar.bounds.get().is_none());
        {
            let mut app = fixture.state.app.borrow_mut();
            for i in 0..15 {
                app.config.add_target(format!("game-{i}.exe"));
                if i % 2 == 0 {
                    app.config.set_target_note_at(i, "note");
                }
            }
            app.rebuild_target_list();
        }
        fixture.send(WM_PAINT, 0, 0);
        assert!(bar.bounds.get().is_some());
        fixture
    }

    #[test]
    fn display_uses_the_native_track_and_leaves_input_on_the_list() {
        let fixture = scrolling_list();
        let list = fixture.list;
        let parent = fixture.window.controls;
        let bar = &fixture.state.target_view.scrollbar;
        let surface = bar.surface.get();
        assert_eq!(
            unsafe { win32::send(surface, WM_NCHITTEST, 0, 0) }.0,
            HTTRANSPARENT as isize
        );
        assert_eq!(
            unsafe { GetWindowLongPtrW(surface, GWL_STYLE) } as u32 & WS_TABSTOP.0,
            0
        );
        let track = win32::client_rect(surface).unwrap();
        let bounds = |hwnd| win32::control_rect_in_parent(parent.hwnd, hwnd).unwrap();
        let native = bounds(list);
        let left = native.left + win32::client_rect(list).unwrap().right;
        assert!(track.right > 0);
        assert_eq!(bounds(surface), RECT { left, ..native });
        let scroll = |command| {
            fixture.send(WM_VSCROLL, command, 0);
            thumb_geometry(list, track).unwrap()
        };
        let start = scroll(SB_TOP.0 as usize);
        let middle = scroll(SB_PAGEDOWN.0 as usize);
        let dragged = scroll(SB_THUMBTRACK.0 as usize | (7 << 16));
        let released = scroll(SB_THUMBPOSITION.0 as usize | (7 << 16));
        assert_eq!(dragged, released);
        assert_eq!(super::super::top_row(list), 7);
        let end = scroll(SB_BOTTOM.0 as usize);
        assert!(
            start.0 < middle.0 && middle.0 < dragged.0 && dragged.0 < end.0,
            "{start:?} {middle:?} {end:?}"
        );
        assert!(end.1 <= track.bottom);
        assert_eq!(scroll(SB_TOP.0 as usize), start);
        assert!(move_pixels(list, edges(5, 10, 280, px(1100)), false));
        assert!(bar.bounds.get().is_none());
        assert_eq!(
            unsafe { GetWindowLongPtrW(surface, GWL_STYLE) } as u32 & WS_VISIBLE.0,
            0
        );
    }

    #[test]
    fn thumb_stays_centered_and_gray_in_both_themes() {
        let fixture = scrolling_list();
        let list = fixture.list;
        let bar = &fixture.state.target_view.scrollbar;
        let (bitmap, draw) = test_draw(bar.surface.get());
        let track = draw.rcItem;
        let (top, bottom, _) = thumb_geometry(list, track).unwrap();
        let y = (top + bottom) / 2;
        for theme in [ResolvedTheme::Light, ResolvedTheme::Dark] {
            let palette = theme.palette();
            let widths = [
                (false, false, palette.scrollbar_thumb),
                (true, false, palette.scrollbar_hover),
                (true, true, palette.scrollbar_pressed),
                (false, true, palette.scrollbar_pressed),
                (false, false, palette.scrollbar_thumb),
            ]
            .map(|(hover, pressed, expected)| {
                bar.hovered.set(hover);
                bar.press(pressed);
                bar.draw(list, &draw, &palette);
                let ink: Vec<_> = (0..track.right)
                    .filter(|&x| bitmap.pixel_at(x, y) != palette.panel)
                    .collect();
                assert!(!ink.is_empty());
                assert_eq!(ink[0] + ink.last().unwrap() + 1, track.right);
                assert_eq!(bitmap.pixel_at(0, track.bottom / 2), palette.panel);
                let color = bitmap.pixel_at(track.right / 2, y);
                assert_eq!(color, expected);
                let [r, g, b, _] = color.0.to_le_bytes();
                assert_eq!((r, g), (g, b));
                ink.len()
            });
            let [idle, hot, down, dragged, restored] = widths;
            assert!(idle < hot);
            assert_eq!((down, dragged, restored), (hot, hot, idle));
        }
    }
}
