use super::super::prelude::*;
use super::{control_is_hovered, invalidate_control, set_transparent_text};
use crate::windows_app::ui::{
    drawing::{CENTERED_TEXT, TextPainter},
    geometry::inset,
    shapes,
    theme::ThemePalette,
    win32::with_window_text,
};
use windows::Win32::UI::Controls::{ODS_DISABLED, ODS_FOCUS, ODS_NOFOCUSRECT, ODS_SELECTED};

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
        let disabled = draw.itemState.0 & ODS_DISABLED.0 != 0;
        Self {
            hovered: !disabled && hovered,
            focused: !disabled && keyboard_focus(draw),
            pressed: !disabled && draw.itemState.0 & ODS_SELECTED.0 != 0,
            disabled,
        }
    }

    pub(in super::super) fn highlighted(&self) -> bool {
        self.hovered || self.focused || self.pressed
    }

    pub(in super::super) fn fill(&self, palette: &ThemePalette, idle: COLORREF) -> COLORREF {
        if self.pressed {
            palette.button_pressed
        } else {
            idle
        }
    }

    pub(in super::super) fn icon_colors(
        &self,
        palette: &ThemePalette,
    ) -> (COLORREF, COLORREF, Option<COLORREF>) {
        if let Some((fill, ink)) = self.contrast(palette) {
            return (fill, ink, Some(ink));
        }
        let fill = self.fill(palette, palette.input);
        if self.highlighted() {
            let border = palette.input_border(self.focused, false);
            (fill, palette.text, Some(border))
        } else if self.disabled {
            (fill, palette.disabled_text, None)
        } else {
            (fill, palette.subtle_text, None)
        }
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
            palette.button_disabled_border,
        )
    } else {
        let hover = state.hovered && !state.pressed;
        let border = if state.focused {
            palette.focus_border
        } else if register && hover {
            palette.subtle_text
        } else if register || hover {
            palette.button_strong_border
        } else {
            palette.button_border
        };
        (state.fill(palette, palette.button), palette.text, border)
    };

    shapes::control_frame(hdc, draw.rcItem, palette.page, bg_color, border_color);
    with_window_text(hwnd, |text| {
        TextPainter::new(hdc, font).wide(
            text,
            draw.rcItem,
            text_color,
            CENTERED_TEXT,
            Some(pixel_center_y_twice(draw.rcItem)),
        );
    });

    true
}

pub(in super::super) fn draw_input_frame(
    draw: &DRAWITEMSTRUCT,
    palette: &ThemePalette,
    border_color: COLORREF,
) -> bool {
    shapes::control_frame(
        draw.hDC,
        draw.rcItem,
        palette.page,
        palette.input,
        border_color,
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
    let (fill, ink, border) = state.icon_colors(palette);
    shapes::fill(draw.hDC, &draw.rcItem, host_background);
    if let Some(border) = border {
        let (width, height) = rect_size(draw.rcItem);
        let padding = px(2);
        let slot = inset(draw.rcItem, padding, padding + (height - width).max(0) / 2);
        shapes::control_frame(draw.hDC, slot, host_background, fill, border);
    }
    TextPainter::new(draw.hDC, icon_font).text(
        glyph,
        draw.rcItem,
        ink,
        CENTERED_TEXT,
        Some(pixel_center_y_twice(draw.rcItem)),
    );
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
