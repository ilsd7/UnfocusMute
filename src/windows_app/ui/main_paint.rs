mod header;
use super::prelude::*;

use super::geometry::scale_edges;
use super::main_layout::TARGET_PANEL;
use super::memory_bitmap::{paint_client, paint_item};
use super::targets::TARGET_NAMED_ROW_HEIGHT;
use super::theme::{SETTINGS_ICON_GLYPH, active_palette};
use super::{AppWindow, popup_menu, shapes};
use windows::Win32::UI::Controls::{ODT_LISTBOX, ODT_MENU};

pub(super) unsafe fn draw_without_app(lparam: LPARAM) -> Option<LRESULT> {
    let draw = unsafe { (lparam.0 as *const DRAWITEMSTRUCT).as_ref() }?;
    if draw.CtlType == ODT_LISTBOX && draw.CtlID == ID_TARGETS as u32 {
        if draw.itemAction != windows::Win32::UI::Controls::ODA_FOCUS {
            win32::invalidate_control(draw.hwndItem);
        }
        return Some(LRESULT(1));
    }
    if !matches!(draw.CtlID as i32, ID_PID_DETAILS_HELP | ID_ADD_SELECTED) {
        return None;
    }
    let font = HGDIOBJ(unsafe { win32::send(draw.hwndItem, WM_GETFONT, 0, 0) }.0 as _);
    if font.0.is_null() {
        return None;
    }
    paint_item(draw, |draw| {
        let palette = active_palette();
        Some(if draw.CtlID as i32 == ID_PID_DETAILS_HELP {
            win32::draw_icon_button_on(draw, font, PID_HELP_GLYPH, &palette, palette.page)
        } else {
            win32::draw_flat_button(draw, font, &palette)
        })
    })
    .map(|drawn| LRESULT(drawn as isize))
}

pub(super) unsafe fn control_color_without_app(
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> Option<LRESULT> {
    match message {
        WM_CTLCOLORBTN if super::theme::high_contrast_is_enabled_or_unknown() => return None,
        WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {}
        _ => return None,
    }
    let palette = active_palette();
    let control = HWND(lparam.0 as _);
    let background = if message == WM_CTLCOLOREDIT
        || (!control.is_invalid() && unsafe { GetDlgCtrlID(control) } == ID_PROCESS_SEARCH_TOGGLE)
    {
        palette.input
    } else {
        palette.page
    };
    let brush = win32::themed_control_color(HDC(wparam.0 as _), palette.text, background)?;
    if message == WM_CTLCOLOREDIT
        && !control.is_invalid()
        && unsafe { win32::send(control, WM_SEARCH_EDIT_BACKGROUND, wparam.0, 0) }.0 != 0
    {
        return Some(LRESULT(unsafe { GetStockObject(NULL_BRUSH) }.0 as isize));
    }
    Some(brush)
}

impl AppWindow {
    pub(super) fn static_control_color(&self, wparam: WPARAM) -> LRESULT {
        let hdc = HDC(wparam.0 as _);
        unsafe {
            SetTextColor(hdc, self.theme.palette.subtle_text);
            SetBkMode(hdc, OPAQUE);
        }
        win32::control_background(hdc, self.theme.palette.panel)
    }

    pub(super) fn measure_item(&self, lparam: LPARAM) -> bool {
        let Some(measure) = (unsafe { (lparam.0 as *mut MEASUREITEMSTRUCT).as_mut() }) else {
            return false;
        };
        if measure.CtlType == ODT_MENU {
            return popup_menu::measure(self.hwnd, self.fonts.body.handle(), measure);
        }
        if measure.CtlID != ID_TARGETS as u32 {
            return false;
        }

        let row = measure.itemID as usize;
        measure.itemHeight = self
            .target_list
            .measure_height(row, TARGET_NAMED_ROW_HEIGHT) as u32;
        true
    }

    pub(super) fn draw_item(&self, lparam: LPARAM) -> bool {
        unsafe { (lparam.0 as *const DRAWITEMSTRUCT).as_ref() }
            .is_some_and(|draw| paint_item(draw, |draw| self.paint_control(draw)).unwrap_or(false))
    }

    fn paint_control(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let body_font = self.fonts.body.handle();
        if draw.CtlType == ODT_MENU {
            return Some(popup_menu::draw(&self.theme, body_font, draw));
        }
        let palette = &self.theme.palette;
        if draw.CtlID == ID_TARGET_SCROLLBAR as u32 {
            self.target_list
                .view
                .scrollbar
                .draw(self.target_list.hwnd, draw, palette);
            return Some(true);
        }
        if let Some(scope) = &self.search.scope
            && scope.draw(draw, body_font, palette)
        {
            return Some(true);
        }
        if let Some(process_picker) = &self.search.picker
            && process_picker.draw(draw)
        {
            return Some(true);
        }
        if draw.hwndItem == self.header.status || draw.hwndItem == self.header.issue_message {
            self.draw_status_badge(draw);
            return Some(true);
        }
        (draw.CtlID == ID_SETTINGS as u32).then(|| {
            win32::draw_icon_button_on(
                draw,
                self.fonts.icon.handle(),
                SETTINGS_ICON_GLYPH,
                palette,
                palette.page,
            )
        })
    }
}

pub(super) fn paint_surface(hwnd: HWND, dc: HDC) {
    paint_client(hwnd, dc, |dc, client| {
        let colors = active_palette();
        shapes::fill(dc, &client, colors.page);
        let panel = scale_edges(TARGET_PANEL, px);
        if unsafe { RectVisible(dc, &panel).as_bool() } {
            shapes::panel(dc, panel, &colors);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_button_distinguishes_enabled_and_focused_states_in_both_themes() {
        use crate::windows_app::ui::{drawing::test_draw, theme::ResolvedTheme};
        use windows::Win32::UI::Controls::{ODS_DISABLED, ODS_FLAGS, ODS_FOCUS, ODS_SELECTED};

        let window = win32::TestWindow::hidden([0; 4]);
        let button = window
            .controls
            .button(ID_ADD_SELECTED, "Register", [0, 0, 96, 32])
            .unwrap();
        let (bitmap, mut draw) = test_draw(button);
        let rect = draw.rcItem;
        let font = unsafe { GetStockObject(DEFAULT_GUI_FONT) };
        for theme in [ResolvedTheme::Light, ResolvedTheme::Dark] {
            let p = theme.palette();
            let outline = p.button_strong_border;
            assert_ne!(outline, p.focus_border);
            for (state, hover, ink, border, fill) in [
                (
                    ODS_DISABLED,
                    false,
                    p.disabled_text,
                    p.button_disabled_border,
                    p.button_disabled,
                ),
                (ODS_FLAGS(0), false, p.text, outline, p.button),
                (ODS_FLAGS(0), true, p.text, p.subtle_text, p.button),
                (ODS_SELECTED, true, p.text, outline, p.button_pressed),
                (ODS_FOCUS, false, p.text, p.focus_border, p.button),
                (ODS_FOCUS, true, p.text, p.focus_border, p.button),
            ] {
                win32::set_hover_feedback(button, button, hover);
                draw.itemState = state;
                assert!(win32::draw_flat_button(&draw, font, &p));
                assert_eq!(unsafe { GetTextColor(bitmap.dc()) }, ink);
                let (x, y) = (rect.right / 2, rect.bottom / 2);
                assert_eq!(bitmap.pixel_at(px(8), y), fill);
                let stroke = crate::windows_app::ui::theme::pixel_scale().max(1.0);
                assert_eq!(bitmap.pixel_at(x, stroke as i32 - 1), border);
                assert_eq!(bitmap.pixel_at(x, stroke.ceil() as i32), fill);
                for (x, y) in [(0, y), (rect.right - 1, y), (x, 0), (x, rect.bottom - 1)] {
                    assert_eq!(bitmap.pixel_at(x, y), border);
                }
            }
        }
    }

    #[test]
    fn search_background_follows_native_text_changes() {
        use crate::windows_app::ui::{memory_bitmap::MemoryBitmap, search_picker::SearchPicker};
        let (_parent, picker) = SearchPicker::message_only();
        picker.set_placeholder("Search", None);
        let bitmap = MemoryBitmap::for_test(8, 8);
        let empty_brush = unsafe { GetStockObject(NULL_BRUSH) }.0 as isize;
        for (text, keeps_background) in [("", true), ("demo.exe", false), ("", true)] {
            win32::set_text(picker.edit(), text);
            let brush = unsafe {
                control_color_without_app(
                    WM_CTLCOLOREDIT,
                    WPARAM(bitmap.dc().0 as usize),
                    LPARAM(picker.edit().0 as isize),
                )
            };
            assert_eq!(brush.unwrap().0 == empty_brush, keeps_background);
        }
    }
}
