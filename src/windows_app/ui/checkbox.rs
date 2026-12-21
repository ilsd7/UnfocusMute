use super::drawing::{CENTERED_TEXT, ELLIPSIZED_LINE, centered_pixel_span};
use super::prelude::*;
use super::shapes;
use super::theme::{active_palette, high_contrast_is_enabled_or_unknown, mix_colors};
use windows::Win32::UI::Controls::{
    CDDS_PREPAINT, CDIS_FOCUS, CDIS_HOT, CDIS_SELECTED, CDRF_DODEFAULT, CDRF_SKIPDEFAULT,
    NM_CUSTOMDRAW, NMCUSTOMDRAW, NMHDR,
};

pub(super) unsafe fn custom_draw_result(lparam: LPARAM, host_surface: Surface) -> Option<LRESULT> {
    let header = unsafe { (lparam.0 as *const NMHDR).as_ref() }?;
    if header.code != NM_CUSTOMDRAW {
        return None;
    }
    let style = unsafe { GetWindowLongPtrW(header.hwndFrom, GWL_STYLE) } as u32;
    if style & BS_TYPEMASK as u32 != BS_AUTOCHECKBOX as u32 {
        return None;
    }
    let draw = unsafe { &*(lparam.0 as *const NMCUSTOMDRAW) };
    let font = HGDIOBJ(unsafe { win32::send(header.hwndFrom, WM_GETFONT, 0, 0) }.0 as _);
    let painted = !font.0.is_null()
        && draw.dwDrawStage == CDDS_PREPAINT
        && !high_contrast_is_enabled_or_unknown()
        && draw_scaled_checkbox(draw, font, style, host_surface);
    Some(LRESULT(if painted {
        CDRF_SKIPDEFAULT
    } else {
        CDRF_DODEFAULT
    } as isize))
}

fn draw_scaled_checkbox(
    draw: &NMCUSTOMDRAW,
    font: HGDIOBJ,
    style: u32,
    host_surface: Surface,
) -> bool {
    let dc = draw.hdc;
    if dc.0.is_null() {
        return false;
    }

    let palette = active_palette();
    let host_background = host_surface.background(&palette);
    let hwnd = draw.hdr.hwndFrom;
    let enabled = unsafe { IsWindowEnabled(hwnd).as_bool() };
    let checked = win32::is_checked(hwnd);
    let (width, height) = rect_size(draw.rc);
    let side = px(shapes::CHECK_SIZE).min(width).min(height);
    if side <= 0 {
        return false;
    }
    let visual_center_twice = pixel_center_y_twice(draw.rc);
    let (top, bottom) = centered_pixel_span(visual_center_twice, side);
    let preferred_gap = px(7);
    let (offset, gap) = if checked
        && unsafe { GetDlgCtrlID(hwnd) } == ID_TOGGLE_PROCESS_DETAILS
        && let Some(room) = pid_room(draw, font, side)
    {
        center_pid(room, preferred_gap)
    } else {
        (0, preferred_gap)
    };
    let left = draw.rc.left + offset;
    let glyph_rect = edges(left, top, left + side, bottom);
    let pressed = enabled && draw.uItemState.contains(CDIS_SELECTED);
    let hot = enabled && draw.uItemState.contains(CDIS_HOT);

    shapes::fill(dc, &draw.rc, host_background);
    if checked {
        let fill = if !enabled {
            palette.disabled_text
        } else if pressed || hot {
            let tint = if pressed { 2 } else { 1 };
            mix_colors(palette.checkbox_checked, palette.text, tint, 8)
        } else {
            palette.checkbox_checked
        };
        shapes::smooth_rounded(dc, glyph_rect, px(6), host_background, fill, None);
        shapes::check(dc, glyph_rect, fill, palette.panel);
    } else {
        let border = if !enabled {
            palette.disabled_text
        } else if hot || pressed {
            palette.focus_border
        } else {
            palette.subtle_text
        };
        let fill = if pressed {
            palette.button_pressed
        } else {
            host_background
        };
        shapes::smooth_rounded(dc, glyph_rect, px(6), host_background, fill, Some(border));
    }

    if enabled && draw.uItemState.contains(CDIS_FOCUS) && win32::show_focus_cues(hwnd) {
        let mut mark = glyph_rect;
        mark.bottom = (glyph_rect.bottom + px(5)).min(draw.rc.bottom);
        shapes::focus_underline(dc, mark, palette.focus_border, 2);
    }

    let text_rect = RECT {
        left: glyph_rect.right + gap,
        ..draw.rc
    };
    let text_color = if enabled {
        palette.text
    } else {
        palette.disabled_text
    };
    win32::with_window_text(hwnd, |text| {
        if text.is_empty() {
            return;
        }
        let painter = TextPainter::new(dc, font);
        let mut size = SIZE::default();
        let wraps = style & BS_MULTILINE as u32 != 0
            && (!unsafe { GetTextExtentPoint32W(dc, text, &mut size) }.as_bool()
                || size.cx > text_rect.right.saturating_sub(text_rect.left).max(1));
        let rtl = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32 & WS_EX_RTLREADING.0 != 0;
        let format = if wraps {
            DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX
        } else {
            ELLIPSIZED_LINE
        };
        painter.wide(
            text,
            text_rect,
            text_color,
            format | win32::rtl_text_format(rtl),
            Some(visual_center_twice),
        );
    });
    true
}

fn pid_room(draw: &NMCUSTOMDRAW, font: HGDIOBJ, glyph_width: i32) -> Option<i32> {
    use super::choice_combo::toolbar_arrow_inset;

    let hwnd = draw.hdr.hwndFrom;
    let parent = unsafe { GetParent(hwnd) }.ok()?;
    let sibling = |id| {
        let control = unsafe { GetDlgItem(Some(parent), id) }.ok()?;
        win32::control_rect_in_parent(parent, control)
    };
    let area = win32::control_rect_in_parent(parent, hwnd)?;
    let left_gap = area.left - sibling(ID_SCOPE_FRAME)?.right + toolbar_arrow_inset();
    let help = sibling(ID_PID_DETAILS_HELP)?;
    let room = help.left - area.left - left_gap - glyph_width;

    // 글꼴의 여백을 빼고 PID의 마지막 획과 물음표의 첫 획을 기준으로 간격을 맞춤
    let painter = TextPainter::new(draw.hdc, font);
    let label = painter.ink_span(PID_LABEL, draw.rc, ELLIPSIZED_LINE)?;
    let question = painter.ink_span(PID_HELP_GLYPH, help, CENTERED_TEXT)?;
    Some(room + question.start - label.end)
}

fn center_pid(room: i32, preferred_gap: i32) -> (i32, i32) {
    let room = room.max(0);
    let gap = preferred_gap.min(room);
    // 남는 픽셀이 홀수면 체크 표시와 글자 사이에서 1px을 빼 양쪽 여백을 맞춤
    let spare = room - gap;
    ((spare + 1) / 2, gap - spare % 2)
}

#[cfg(test)]
#[test]
fn pid_spacing_balances_both_sides_even_with_odd_pixel_widths() {
    for gap in 2..=28 {
        for room in 0..=gap + 30 {
            let (left, inner) = center_pid(room, gap);
            assert_eq!(left, room - left - inner);
            let available = gap.min(room);
            assert!((available - 1..=available).contains(&inner));
        }
    }
}

#[cfg(test)]
#[test]
fn check_stays_centered_with_smooth_edges_at_different_scales() {
    use super::memory_bitmap::MemoryBitmap;

    for side in [13, 20, 39] {
        let mut bitmap = MemoryBitmap::for_test(side, side);
        bitmap.pixels().fill(0);
        shapes::check(
            bitmap.dc(),
            edges(0, 0, side, side),
            COLORREF(0),
            COLORREF(0xffffff),
        );
        let pixels = bitmap.pixels();
        let w = side as usize;
        let center = super::drawing::text_ink_center_twice(pixels, w, 0..w, |p| p & 255 >= 128);
        assert!(center.unwrap().abs_diff(side - 1) <= 1);
        assert!(pixels.iter().any(|p| (1..255).contains(&(p & 255))));
    }
}
