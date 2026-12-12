mod accent;

use super::drawing::{TextPainter, centered_pixel_span};
use super::geometry::{edges, rect_size};
use super::memory_bitmap::edit_region;
use super::theme::{
    ResolvedTheme, ThemePalette, active_theme, high_contrast_is_enabled_or_unknown, px, ui_dpi,
};
use super::{shapes, win32};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    DRAW_TEXT_FORMAT, DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER,
    DT_WORDBREAK, GetTextExtentPoint32W, HGDIOBJ,
};

use windows::Win32::UI::Controls::{
    BP_CHECKBOX, CBS_CHECKEDDISABLED, CBS_CHECKEDHOT, CBS_CHECKEDNORMAL, CBS_CHECKEDPRESSED,
    CBS_UNCHECKEDDISABLED, CBS_UNCHECKEDHOT, CBS_UNCHECKEDNORMAL, CBS_UNCHECKEDPRESSED,
    CDDS_PREPAINT, CDIS_FOCUS, CDIS_HOT, CDIS_SELECTED, CDRF_DODEFAULT, CDRF_SKIPDEFAULT,
    DrawThemeBackground, GetThemePartSize, HTHEME, NM_CUSTOMDRAW, NMCUSTOMDRAW, NMHDR, TS_DRAW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::IsWindowEnabled;
use windows::Win32::UI::WindowsAndMessaging::{
    BS_AUTOCHECKBOX, BS_MULTILINE, BS_TYPEMASK, GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW,
    UISF_HIDEFOCUS, WM_GETFONT, WM_QUERYUISTATE, WS_EX_RTLREADING,
};
use windows::core::{Owned, PCWSTR};

#[link(name = "uxtheme")]
unsafe extern "system" {
    #[link_name = "OpenThemeDataForDpi"]
    fn open_theme_data_for_dpi(hwnd: HWND, class_list: PCWSTR, dpi: u32) -> HTHEME;
}

#[derive(Clone, Copy)]
pub(super) enum HostSurface {
    Page,
    Panel,
}

impl HostSurface {
    pub(super) fn background(self, palette: &ThemePalette) -> COLORREF {
        match self {
            Self::Page => palette.page,
            Self::Panel => palette.panel,
        }
    }
}

/// 기본 체크 표시는 창을 확대해도 그대로라서 창 배율에 맞춰 따로 그림
pub(super) unsafe fn custom_draw_result(
    lparam: LPARAM,
    host_surface: HostSurface,
) -> Option<LRESULT> {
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
    host_surface: HostSurface,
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
    let glyph_rect = edges(
        draw.rc.left,
        glyph_top,
        draw.rc.left + glyph_width,
        glyph_bottom,
    );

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
        left: glyph_rect.right + px(7),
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
    fn checkbox_text_wraps_only_when_multiline() {
        for multiline in [false, true] {
            let format = checkbox_text_format(multiline);
            assert_eq!(format.contains(DT_WORDBREAK), multiline);
            assert_eq!(format.contains(DT_SINGLELINE), !multiline);
            assert_eq!(format.contains(DT_VCENTER), !multiline);
        }
    }
}
