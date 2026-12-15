mod accent;
use super::prelude::*;

use super::drawing::centered_pixel_span;
use super::memory_bitmap::edit_region;
use super::shapes;
use super::theme::{ResolvedTheme, active_theme, high_contrast_is_enabled_or_unknown, ui_dpi};

use windows::Win32::UI::Controls::{
    BP_CHECKBOX, CBS_CHECKEDDISABLED, CBS_CHECKEDHOT, CBS_CHECKEDNORMAL, CBS_CHECKEDPRESSED,
    CBS_UNCHECKEDDISABLED, CBS_UNCHECKEDHOT, CBS_UNCHECKEDNORMAL, CBS_UNCHECKEDPRESSED,
    CDDS_PREPAINT, CDIS_FOCUS, CDIS_HOT, CDIS_SELECTED, CDRF_DODEFAULT, CDRF_SKIPDEFAULT,
    DrawThemeBackground, GetThemePartSize, HTHEME, NM_CUSTOMDRAW, NMCUSTOMDRAW, NMHDR, TS_DRAW,
};

#[link(name = "uxtheme")]
unsafe extern "system" {
    #[link_name = "OpenThemeDataForDpi"]
    fn open_theme_data_for_dpi(hwnd: HWND, class_list: PCWSTR, dpi: u32) -> HTHEME;
}

/// 기본 체크 표시는 창을 확대해도 그대로라서 창 배율에 맞춰 따로 그림
pub(super) unsafe fn custom_draw_result(lparam: LPARAM, host_surface: Surface) -> Option<LRESULT> {
    let header = unsafe { (lparam.0 as *const NMHDR).as_ref() }?;
    if header.code != NM_CUSTOMDRAW {
        return None;
    }
    let style = (unsafe { auto_checkbox_style(header.hwndFrom) })?;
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

    let resolved = active_theme();
    let palette = resolved.palette();
    let host_background = host_surface.background(&palette);
    let hwnd = draw.hdr.hwndFrom;
    let enabled = unsafe { IsWindowEnabled(hwnd).as_bool() };
    let checked = win32::is_checked(hwnd);
    let hot = draw.uItemState.contains(CDIS_HOT);
    let pressed = draw.uItemState.contains(CDIS_SELECTED);
    let theme_states = match (enabled, pressed, hot) {
        (false, _, _) => [CBS_UNCHECKEDDISABLED, CBS_CHECKEDDISABLED],
        (true, true, _) => [CBS_UNCHECKEDPRESSED, CBS_CHECKEDPRESSED],
        (true, false, true) => [CBS_UNCHECKEDHOT, CBS_CHECKEDHOT],
        (true, false, false) => [CBS_UNCHECKEDNORMAL, CBS_CHECKEDNORMAL],
    };
    let state = theme_states[usize::from(checked)].0;

    let theme = unsafe {
        Owned::new(open_theme_data_for_dpi(
            hwnd,
            windows::core::w!("Button"),
            ui_dpi(),
        ))
    };
    if theme.is_invalid() {
        return false;
    }
    let Ok(size) =
        (unsafe { GetThemePartSize(*theme, Some(dc), BP_CHECKBOX.0, state, None, TS_DRAW) })
    else {
        return false;
    };

    let (control_width, control_height) = rect_size(draw.rc);
    if control_width <= 0 || control_height <= 0 {
        return false;
    }
    let glyph_width = size.cx.clamp(1, control_width);
    let glyph_height = size.cy.clamp(1, control_height);
    let visual_center_twice = draw.rc.top + draw.rc.bottom - 1;
    let (glyph_top, glyph_bottom) = centered_pixel_span(visual_center_twice, glyph_height);
    let (offset, gap) = if unsafe { GetDlgCtrlID(hwnd) } == ID_TOGGLE_PROCESS_DETAILS {
        pid_spacing(draw, font, glyph_width, checked, &palette).unwrap_or((0, px(7)))
    } else {
        (0, px(7))
    };
    let left = draw.rc.left + offset;
    let glyph_rect = edges(left, glyph_top, left + glyph_width, glyph_bottom);

    shapes::fill(dc, &draw.rc, host_background);
    if unsafe { DrawThemeBackground(*theme, dc, BP_CHECKBOX.0, state, &glyph_rect, None) }.is_err()
    {
        return false;
    }

    if resolved == ResolvedTheme::Dark && enabled && checked {
        edit_region(dc, glyph_rect, |pixels| {
            accent::tint(pixels, host_background, palette.checkbox_checked)
        });
    }

    if enabled
        && draw.uItemState.contains(CDIS_FOCUS)
        && unsafe { win32::send(hwnd, WM_QUERYUISTATE, 0, 0) }.0 & UISF_HIDEFOCUS as isize == 0
    {
        let mut mark = glyph_rect;
        mark.bottom = (glyph_rect.bottom + px(5)).min(draw.rc.bottom);
        shapes::focus_underline(dc, mark, palette.link, 2);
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
        let format = checkbox_text_format(wraps) | win32::rtl_text_format(rtl);
        painter.wide(
            text,
            text_rect,
            text_color,
            format,
            Some(visual_center_twice),
        );
    });
    true
}

fn pid_spacing(
    draw: &NMCUSTOMDRAW,
    font: HGDIOBJ,
    glyph_width: i32,
    checked: bool,
    palette: &ThemePalette,
) -> Option<(i32, i32)> {
    use super::{choice_combo::toolbar_arrow_inset, drawing, memory_bitmap::MemoryBitmap};

    let hwnd = draw.hdr.hwndFrom;
    let parent = unsafe { GetParent(hwnd) }.ok()?;
    let sibling = |id| {
        let control = unsafe { GetDlgItem(Some(parent), id) }.ok()?;
        win32::control_rect_in_parent(parent, control)
    };
    let area = win32::control_rect_in_parent(parent, hwnd)?;
    let left_gap = area.left - sibling(ID_SCOPE_FRAME)?.right + toolbar_arrow_inset();
    let (width, height) = rect_size(draw.rc);
    let mut mask = MemoryBitmap::new(draw.hdc, width, height)?;
    let bg = palette.page.0.swap_bytes() >> 8;
    let bounds = edges(0, 0, width, height);

    // 글꼴의 오른쪽 여백을 제외하고 PID의 마지막 획까지 측정
    mask.pixels().fill(bg);
    win32::with_window_text(hwnd, |label| {
        TextPainter::new(mask.dc(), font).wide(
            label,
            bounds,
            palette.text,
            checkbox_text_format(false),
            None,
        );
    });
    let label_end = ink_columns(mask.pixels(), width, palette.text, palette.page).next_back()? + 1;

    // PID를 켜면 등록 버튼 대신 물음표가 오른쪽 경계가 됨
    let right = if checked {
        let help = sibling(ID_PID_DETAILS_HELP)?;
        let bounds = edges(0, 0, rect_size(help).0, height);
        mask.pixels().fill(bg);
        drawing::draw_centered_icon(mask.dc(), font, "?", bounds, palette.subtle_text);
        help.left + ink_columns(mask.pixels(), width, palette.subtle_text, palette.page).next()?
    } else {
        sibling(ID_ADD_SELECTED)?.left
    };
    let room = right - area.left - left_gap - glyph_width - label_end;
    Some(center_pid(room, px(7)))
}

fn ink_columns(
    pixels: &[u32],
    width: i32,
    color: COLORREF,
    background: COLORREF,
) -> impl DoubleEndedIterator<Item = i32> + '_ {
    let visible = super::drawing::visible_ink(color, background);
    (0..width).filter(move |&x| {
        pixels
            .chunks_exact(width as usize)
            .any(|row| visible(row[x as usize]))
    })
}

fn center_pid(room: i32, preferred_gap: i32) -> (i32, i32) {
    let room = room.max(0);
    let gap = preferred_gap.min(room);
    // 남는 픽셀이 홀수면 체크 표시와 글자 사이에서 1px을 빼 양쪽 여백을 맞춤
    let spare = room - gap;
    ((spare + 1) / 2, gap - spare % 2)
}

fn checkbox_text_format(multiline: bool) -> DRAW_TEXT_FORMAT {
    let layout = if multiline {
        DT_WORDBREAK
    } else {
        DT_SINGLELINE | DT_VCENTER
    };
    layout | DT_LEFT | DT_END_ELLIPSIS | DT_NOPREFIX
}

unsafe fn auto_checkbox_style(hwnd: HWND) -> Option<u32> {
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    (style & BS_TYPEMASK as u32 == BS_AUTOCHECKBOX as u32).then_some(style)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(center_pid(11, 7), (2, 7));
    }

    #[test]
    fn checkbox_text_wraps_only_when_multiline() {
        for multiline in [false, true] {
            let format = checkbox_text_format(multiline);
            assert_eq!(format.contains(DT_WORDBREAK), multiline);
            assert_eq!(format.contains(DT_SINGLELINE), !multiline);
            assert_eq!(format.contains(DT_VCENTER), !multiline);
        }
    }
}
