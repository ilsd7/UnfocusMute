use super::super::prelude::*;
use super::{control_is_hovered, invalidate_control, set_transparent_text};
use crate::windows_app::ui::{
    drawing::{CENTERED_TEXT, TextPainter, draw_centered_icon},
    geometry::inset,
    shapes,
    theme::ThemePalette,
    win32::with_window_text,
};
use windows::Win32::UI::Controls::ODS_NOFOCUSRECT;
use windows::Win32::UI::Controls::{ODS_DISABLED, ODS_FOCUS, ODS_SELECTED};

pub(in super::super) unsafe fn control_paint_message(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    checkboxes: Option<crate::windows_app::ui::theme::Surface>,
) -> Option<LRESULT> {
    use crate::windows_app::ui::{checkbox, popup_list};
    match message {
        WM_REDRAW_DEFERRED_CONTROL => {
            unsafe { redraw_deferred_control(hwnd, wp) };
            Some(LRESULT(0))
        }
        WM_CTLCOLORLISTBOX => Some(popup_list::control_color(wp)),
        WM_NOTIFY => unsafe { checkbox::custom_draw_result(lp, checkboxes?) },
        _ => unsafe { popup_list::owner_draw(message, lp) },
    }
}

pub(in super::super) fn static_label_color(
    dc: HDC,
    color: COLORREF,
    background: COLORREF,
) -> LRESULT {
    set_transparent_text(dc, color);
    background_brush(dc, background)
}

pub(in super::super) fn keyboard_focus(draw: &DRAWITEMSTRUCT) -> bool {
    draw.itemState.0 & (ODS_FOCUS.0 | ODS_NOFOCUSRECT.0) == ODS_FOCUS.0
}

pub(in super::super) struct ButtonState {
    pub(in super::super) hovered: bool,
    pub(in super::super) focused: bool,
    pub(in super::super) pressed: bool,
    pub(in super::super) disabled: bool,
}

impl ButtonState {
    pub(in super::super) fn from_draw(draw: &DRAWITEMSTRUCT) -> Self {
        Self::with_hover(draw, control_is_hovered(draw.hwndItem, draw.hwndItem))
    }

    pub(in super::super) fn with_hover(draw: &DRAWITEMSTRUCT, hovered: bool) -> Self {
        Self {
            hovered,
            focused: keyboard_focus(draw),
            pressed: draw.itemState.0 & ODS_SELECTED.0 != 0,
            disabled: draw.itemState.0 & ODS_DISABLED.0 != 0,
        }
    }

    pub(in super::super) fn highlighted(&self) -> bool {
        self.hovered || self.focused || self.pressed
    }

    pub(in super::super) fn contrast(
        &self,
        palette: &ThemePalette,
    ) -> Option<(COLORREF, COLORREF)> {
        palette.contrast_button(self.highlighted(), self.disabled)
    }
}

pub(in super::super) fn draw_flat_button(
    draw: &DRAWITEMSTRUCT,
    font: HGDIOBJ,
    palette: &ThemePalette,
) -> bool {
    draw_flat_button_with_offset(draw, font, palette, 0)
}

pub(in super::super) fn draw_flat_button_with_offset(
    draw: &DRAWITEMSTRUCT,
    font: HGDIOBJ,
    palette: &ThemePalette,
    offset_twice: i32,
) -> bool {
    let hwnd = draw.hwndItem;
    let hdc = draw.hDC;

    let state = ButtonState::from_draw(draw);
    let register = draw.CtlID == ID_ADD_SELECTED as u32;

    let (bg_color, text_color, border_color) = if let Some((bg, ink)) = state.contrast(palette) {
        (bg, ink, ink)
    } else if state.disabled {
        (
            palette.button_disabled,
            palette.disabled_text,
            palette.border,
        )
    } else {
        let background = if state.pressed {
            palette.button_pressed
        } else if state.highlighted() {
            palette.button_hover
        } else {
            palette.button
        };
        let border = match (state.focused, register) {
            (false, _) => palette.button_border,
            (true, true) => palette.subtle_text,
            (true, false) => palette.link,
        };
        (background, palette.text, border)
    };

    shapes::fill(hdc, &draw.rcItem, palette.page);
    let button_rect = if register {
        draw.rcItem
    } else {
        inset(draw.rcItem, px(1), px(1))
    };
    shapes::rounded(
        hdc,
        button_rect,
        px(12),
        bg_color,
        border_color,
        PS_INSIDEFRAME,
    );
    with_window_text(hwnd, |text| {
        TextPainter::new(hdc, font).wide(
            text,
            button_rect,
            text_color,
            CENTERED_TEXT,
            Some(button_rect.top + button_rect.bottom - 1 + offset_twice),
        );
    });

    true
}

pub(in super::super) fn draw_input_frame(
    draw: &DRAWITEMSTRUCT,
    palette: &ThemePalette,
    border_color: COLORREF,
) -> bool {
    shapes::fill(draw.hDC, &draw.rcItem, palette.page);
    shapes::rounded(
        draw.hDC,
        draw.rcItem,
        px(12).max(1),
        palette.input,
        border_color,
        PS_INSIDEFRAME,
    );
    true
}

pub(in super::super) fn draw_icon_button_on(
    draw: &DRAWITEMSTRUCT,
    icon_font: HGDIOBJ,
    glyph: &str,
    palette: &ThemePalette,
    host_background: COLORREF,
) -> bool {
    let state = ButtonState::from_draw(draw);
    let contrast = state.contrast(palette);
    shapes::fill(draw.hDC, &draw.rcItem, host_background);
    let fill = if state.pressed {
        palette.button_pressed
    } else {
        palette.selected_row
    };
    let border = if state.focused { palette.link } else { fill };
    let ink = if state.disabled {
        palette.disabled_text
    } else if state.hovered {
        palette.text
    } else {
        palette.subtle_text
    };
    let (fill, border, ink) = contrast.map_or((fill, border, ink), |(bg, fg)| (bg, fg, fg));
    if contrast.is_some() || state.highlighted() {
        shapes::rounded(
            draw.hDC,
            inset(draw.rcItem, px(2), px(2)),
            px(6).max(1) * 2,
            fill,
            border,
            PS_SOLID,
        );
    }
    let offset = i32::from(state.pressed) * px(1);
    let glyph_rect = edges(
        draw.rcItem.left + offset,
        draw.rcItem.top + offset,
        draw.rcItem.right + offset,
        draw.rcItem.bottom + offset,
    );
    draw_centered_icon(draw.hDC, icon_font, glyph, glyph_rect, ink);
    true
}

/// 목록 갱신 중에는 기본색이 깜빡이지 않도록 WM_DRAWITEM에 응답만 하고 실제 그리기는 다음 메시지로 미룸
pub(in super::super) unsafe fn defer_reentrant_owner_draw(
    parent: HWND,
    message: u32,
    lparam: LPARAM,
) -> Option<LRESULT> {
    if message != WM_DRAWITEM {
        return None;
    }
    let draw = unsafe { (lparam.0 as *const DRAWITEMSTRUCT).as_ref() }?;
    if !draw.hwndItem.0.is_null() {
        unsafe {
            let _ = PostMessageW(
                Some(parent),
                WM_REDRAW_DEFERRED_CONTROL,
                WPARAM(draw.hwndItem.0 as usize),
                LPARAM(0),
            );
        }
    }
    Some(LRESULT(1))
}

pub(in super::super) unsafe fn redraw_deferred_control(parent: HWND, wparam: WPARAM) {
    let hwnd = HWND(wparam.0 as _);
    if hwnd.0.is_null()
        || unsafe { !IsWindow(Some(hwnd)).as_bool() }
        || unsafe { !IsChild(parent, hwnd).as_bool() }
    {
        return;
    }
    invalidate_control(hwnd);
}

pub(in super::super) fn themed_control_color(
    dc: HDC,
    text: COLORREF,
    background: COLORREF,
) -> Option<LRESULT> {
    if dc.is_invalid() {
        return None;
    }
    set_transparent_text(dc, text);
    let brush = control_background(dc, background);
    (brush.0 != 0).then_some(brush)
}

pub(in super::super) fn control_background(dc: HDC, color: COLORREF) -> LRESULT {
    unsafe { SetBkColor(dc, color) };
    background_brush(dc, color)
}

fn background_brush(dc: HDC, color: COLORREF) -> LRESULT {
    unsafe {
        SetDCBrushColor(dc, color);
        LRESULT(GetStockObject(DC_BRUSH).0 as isize)
    }
}
