use super::super::{
    constants::{ID_PROCESS_SOURCE, ID_TARGETS},
    drawing,
    geometry::{edges, inset},
    process_choice::compact_group_label,
    shapes,
    theme::{ThemePalette, active_palette, px},
    win32,
};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT};
use windows::Win32::Graphics::Gdi::{DrawFocusRect, HGDIOBJ};
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, DRAWITEMSTRUCT_CTL_TYPE, MEASUREITEMSTRUCT, ODS_COMBOBOXEDIT, ODS_DISABLED,
    ODS_SELECTED, ODT_COMBOBOX, ODT_LISTBOX,
};
use windows::Win32::UI::WindowsAndMessaging::{WM_DRAWITEM, WM_GETFONT, WM_MEASUREITEM};

const MIN_ROW_HEIGHT: i32 = 26;
pub(in crate::windows_app::ui) const TEXT_INSET: i32 = 12;

pub(in crate::windows_app::ui) fn row_height(hwnd: HWND, font: HGDIOBJ) -> i32 {
    (win32::font_text_height(hwnd, font).unwrap_or_default() + px(8)).max(px(MIN_ROW_HEIGHT))
}

fn is_picker(kind: DRAWITEMSTRUCT_CTL_TYPE, id: u32) -> bool {
    kind == ODT_COMBOBOX || (kind == ODT_LISTBOX && id != ID_TARGETS as u32)
}

// 목록을 갱신하는 중에도 WM_DRAWITEM이 올 수 있어 컨트롤에 이미 들어 있는 문자열을 사용
pub(in crate::windows_app::ui) unsafe fn owner_draw(message: u32, lp: LPARAM) -> Option<LRESULT> {
    match message {
        WM_MEASUREITEM => {
            let m = unsafe { (lp.0 as *mut MEASUREITEMSTRUCT).as_mut() }?;
            is_picker(m.CtlType, m.CtlID).then_some(())?;
            m.itemHeight = px(MIN_ROW_HEIGHT) as u32;
        }
        WM_DRAWITEM => {
            let d = unsafe { (lp.0 as *const DRAWITEMSTRUCT).as_ref() }?;
            is_picker(d.CtlType, d.CtlID).then_some(())?;
            super::super::memory_bitmap::paint_item(d, |item| {
                paint(item, &active_palette());
                Some(true)
            });
        }
        _ => return None,
    }
    Some(LRESULT(1))
}

fn paint(d: &DRAWITEMSTRUCT, palette: &ThemePalette) {
    let state = d.itemState.0;
    let selected = state & ODS_SELECTED.0 != 0 && state & ODS_COMBOBOXEDIT.0 == 0;
    let disabled = state & ODS_DISABLED.0 != 0;
    let contrast = palette.contrast_row(selected, disabled);
    let custom_selection = selected && contrast.is_none();
    let (background, ink) = contrast.unwrap_or((
        palette.panel,
        if disabled {
            palette.disabled_text
        } else {
            palette.text
        },
    ));
    shapes::fill(d.hDC, &d.rcItem, background);
    if custom_selection {
        shapes::menu_selection(d.hDC, d.rcItem, palette);
        // 검색 범위는 항목이 둘뿐이라 강조 막대 없이 배경색만 사용
        if d.CtlID != ID_PROCESS_SOURCE as u32 {
            let left = d.rcItem.left + px(3) * 2;
            let center = (d.rcItem.top + d.rcItem.bottom) / 2;
            let marker = edges(left, center - px(5), left + px(2).max(1), center + px(5));
            shapes::fill(d.hDC, &marker, palette.link);
        }
    }
    if d.itemID == u32::MAX {
        return;
    }
    let items = if d.CtlType == ODT_COMBOBOX {
        win32::NativeItems::Combo(d.hwndItem)
    } else {
        win32::NativeItems::List(d.hwndItem)
    };
    win32::with_saved_dc(d.hDC, || {
        let text = || {
            let font = HGDIOBJ(unsafe { win32::send(d.hwndItem, WM_GETFONT, 0, 0) }.0 as _);
            (font, items.label(d.itemID as usize))
        };
        let rect = inset(d.rcItem, px(TEXT_INSET), 0);
        let text_background = if custom_selection {
            palette.button_pressed
        } else {
            background
        };
        if d.CtlType != ODT_LISTBOX
            || super::process_row::draw(
                d,
                rect,
                (ink, text_background),
                super::super::search_picker::row_images(d.hwndItem).as_deref(),
                text,
            )
            .is_none()
        {
            let (font, mut text) = text();
            let painter = drawing::TextPainter::new(d.hDC, font);
            if d.CtlType == ODT_LISTBOX && compact_group_label(&mut text, d.itemData).is_none() {
                painter.process_label_wide(&mut text, rect, ink);
            } else {
                painter.wide(&mut text, rect, ink, drawing::ELLIPSIZED_LINE, None);
            }
        }
        if contrast.is_some() && win32::keyboard_focus(d) {
            unsafe {
                let _ = DrawFocusRect(d.hDC, &d.rcItem);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_app::ui::{
        constants::{ID_LANGUAGE_PROMPT_COMBO, ID_SETTINGS_WINDOW_LANGUAGE},
        memory_bitmap::MemoryBitmap,
    };

    #[test]
    fn only_the_process_source_picker_omits_the_selection_marker() {
        let row = edges(0, 0, px(96), px(MIN_ROW_HEIGHT));
        let bitmap = MemoryBitmap::for_test(row.right, row.bottom);
        let palette = crate::windows_app::ui::theme::ResolvedTheme::Light.palette();
        for (kind, id, expected) in [
            (ODT_COMBOBOX, ID_PROCESS_SOURCE, palette.button_pressed),
            (ODT_COMBOBOX, ID_SETTINGS_WINDOW_LANGUAGE, palette.link),
            (ODT_COMBOBOX, ID_LANGUAGE_PROMPT_COMBO, palette.link),
            (ODT_LISTBOX, 0, palette.link),
        ] {
            let item = DRAWITEMSTRUCT {
                CtlType: kind,
                CtlID: id as u32,
                itemID: u32::MAX,
                itemState: ODS_SELECTED,
                rcItem: row,
                hDC: bitmap.dc(),
                ..Default::default()
            };
            paint(&item, &palette);
            let color = bitmap.pixel_at(2 * px(3), row.bottom / 2);
            assert_eq!(color, expected, "picker {id}");
        }
    }
}
