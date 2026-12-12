mod header;
mod target_row;

use super::constants::{
    ID_ADD_SELECTED, ID_PID_DETAILS_HELP, ID_PROCESS_SEARCH_TOGGLE, ID_SETTINGS, ID_TARGETS,
    WM_SEARCH_EDIT_BACKGROUND,
};
use super::geometry::scale_edges;
use super::main_layout::TARGET_PANEL;
use super::memory_bitmap::{paint_client, paint_item};
use super::target_model::TARGET_NOTE_ROW_HEIGHT;
use super::theme::{active_palette, px};
use super::win32;
use super::{AppWindow, popup_menu, shapes, targets::selection};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetStockObject, HDC, HGDIOBJ, NULL_BRUSH, OPAQUE, PS_SOLID, RectVisible, SetBkMode,
    SetTextColor,
};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODT_LISTBOX, ODT_MENU};
use windows::Win32::UI::WindowsAndMessaging::{
    GetDlgCtrlID, WM_CTLCOLORBTN, WM_CTLCOLOREDIT, WM_GETFONT,
};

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
            win32::draw_icon_button_on(draw, font, "?", &palette, palette.page)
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
    pub(super) fn paint_target_list(&self, list: HWND, dc: HDC, top_row: usize, gap: i32) {
        paint_client(list, dc, |dc, client| {
            shapes::fill(dc, &client, self.theme.palette.panel);
            let first = top_row.saturating_sub(usize::from(gap > 0));
            for row in first..self.target_list.rows.len() {
                let Some(rect) = super::targets::displayed_row_rect(list, row, gap)
                    .filter(|rect| rect.top < client.bottom)
                else {
                    break;
                };
                let selected = selection::selected(list, row);
                target_row::paint(self, row, rect, dc, selected);
            }
        });
    }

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

        measure.itemHeight =
            self.measure_target_height(measure.itemID as usize, TARGET_NOTE_ROW_HEIGHT) as u32;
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
        if let Some(scope) = &self.search.scope
            && scope.draw(draw, body_font, &self.theme.palette)
        {
            return Some(true);
        }
        if let Some(process_picker) = &self.search.picker
            && process_picker.draw(draw)
        {
            return Some(true);
        }
        if draw.hwndItem == self.controls.status || draw.hwndItem == self.controls.issue_message {
            self.draw_status_badge(draw);
            return Some(true);
        }
        (draw.CtlID == ID_SETTINGS as u32).then(|| {
            self.draw_settings_button(draw);
            true
        })
    }
}

pub(super) fn paint_surface(hwnd: HWND, dc: HDC) {
    paint_client(hwnd, dc, |dc, client| {
        let colors = active_palette();
        shapes::fill(dc, &client, colors.page);
        let panel = scale_edges(TARGET_PANEL, px);
        if unsafe { RectVisible(dc, &panel).as_bool() } {
            shapes::rounded(dc, panel, px(10) * 2, colors.panel, colors.border, PS_SOLID);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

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
