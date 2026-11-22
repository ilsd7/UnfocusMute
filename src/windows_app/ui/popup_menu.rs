mod tracking;
use tracking::MenuTracking;
pub(super) use tracking::{finish_incompatible_menu, init_popup};

use super::geometry::inset;
use super::theme::{ThemeSurface, px};
use super::win32::with_utf16;
use super::{drawing, shapes, theme, win32};
use std::mem::size_of;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{HBRUSH, HGDIOBJ};
use windows::Win32::UI::Controls::ODS_GRAYED;
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_DISABLED, ODS_SELECTED};
use windows::Win32::UI::WindowsAndMessaging::{
    CreatePopupMenu, HMENU, TPM_RETURNCMD, TPM_RIGHTBUTTON, TRACK_POPUP_MENU_FLAGS, TrackPopupMenu,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetMenuItemCount, GetMenuItemID, GetMenuStringW, InsertMenuItemW, MENUINFO, MENUITEMINFOW,
    MF_BYCOMMAND, MFS_DISABLED, MFT_OWNERDRAW, MFT_SEPARATOR, MIIM_DATA, MIIM_FTYPE, MIIM_ID,
    MIIM_STATE, MIIM_STRING, MIM_BACKGROUND, MIM_STYLE, MNS_NOCHECK, SetMenuInfo,
};
use windows::core::{Owned, PWSTR};

const MIN_ITEM_HEIGHT: i32 = 30;
const TEXT_INSET: i32 = 14;
const EDGE_PADDING_ID: u32 = 0xfffe;

pub(super) enum MenuItem<'a> {
    Command(i32, &'a str),
    Status(&'a str),
    Separator,
    EdgePadding,
}

impl MenuItem<'_> {
    fn label(&self) -> Option<&str> {
        match self {
            Self::Command(_, label) | Self::Status(label) => Some(label),
            Self::Separator | Self::EdgePadding => None,
        }
    }
}

pub(super) fn show(
    parent: HWND,
    point: POINT,
    from_keyboard: bool,
    items: &[MenuItem<'_>],
) -> Option<i32> {
    let background = (!theme::high_contrast_is_enabled_or_unknown()).then(theme::panel_brush);
    let menu = create_menu(items, background)?;
    unsafe {
        let _tracking = MenuTracking::install(parent, *menu, from_keyboard, background.is_some());
        let flags = TRACK_POPUP_MENU_FLAGS(TPM_RIGHTBUTTON.0 | TPM_RETURNCMD.0);
        let selected = TrackPopupMenu(*menu, flags, point.x, point.y, None, parent, None);
        (selected.0 != 0).then_some(selected.0)
    }
}

fn create_menu(items: &[MenuItem<'_>], background: Option<HBRUSH>) -> Option<Owned<HMENU>> {
    let menu = unsafe { Owned::new(CreatePopupMenu().ok()?) };
    let padding = |item: Option<&MenuItem<'_>>| {
        (background.is_some() && matches!(item, Some(MenuItem::Command(..))))
            .then_some(&MenuItem::EdgePadding)
    };
    let rows = padding(items.first())
        .into_iter()
        .chain(items)
        .chain(padding(items.last()));
    for (position, item) in rows.enumerate() {
        let mut info = MENUITEMINFOW {
            cbSize: size_of::<MENUITEMINFOW>() as u32,
            fMask: MIIM_FTYPE | MIIM_STATE | MIIM_ID,
            ..Default::default()
        };
        match item {
            MenuItem::Command(id, _) => info.wID = *id as u32,
            MenuItem::Status(_) => info.fState = MFS_DISABLED,
            MenuItem::Separator => info.fType = MFT_SEPARATOR,
            MenuItem::EdgePadding => {
                info.wID = EDGE_PADDING_ID;
                info.fType = MFT_SEPARATOR;
            }
        }
        if background.is_some() {
            info.fMask |= MIIM_DATA;
            info.fType |= MFT_OWNERDRAW;
        }
        let insert = |info: &MENUITEMINFOW| unsafe {
            InsertMenuItemW(*menu, position as u32, true, info).ok()
        };
        if let Some(text) = item.label() {
            // 직접 그리는 메뉴도 스크린 리더가 읽을 수 있도록 Windows에 항목 이름을 등록
            if background.is_some() {
                info.dwItemData = (*menu).0 as usize;
            }
            info.fMask |= MIIM_STRING;
            with_utf16(text, Some(0), &mut [0; 128], |wide| {
                info.dwTypeData = PWSTR(wide.as_mut_ptr());
                insert(&info)
            })?;
        } else {
            insert(&info)?;
        }
    }
    if let Some(brush) = background {
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_STYLE,
            dwStyle: MNS_NOCHECK,
            hbrBack: brush,
            ..Default::default()
        };
        unsafe { SetMenuInfo(*menu, &info) }.ok()?;
    }
    Some(menu)
}

fn with_menu_label<R>(menu: HMENU, id: u32, use_text: impl FnOnce(&mut [u16]) -> R) -> R {
    win32::with_native_text(
        |buffer| unsafe { GetMenuStringW(menu, id, buffer, MF_BYCOMMAND) }.max(0) as usize,
        use_text,
    )
}

fn edge_insets(menu: HMENU, id: u32) -> (i32, i32) {
    let last = unsafe { GetMenuItemCount(Some(menu)) } - 1;
    let inset = |edge, neighbor| {
        if unsafe { GetMenuItemID(menu, edge) } == EDGE_PADDING_ID
            && unsafe { GetMenuItemID(menu, neighbor) } == id
        {
            shapes::menu_selection_vertical_inset()
        } else {
            0
        }
    };
    (inset(0, 1), inset(last, last - 1))
}

pub(super) fn measure(hwnd: HWND, font: HGDIOBJ, measure: &mut MEASUREITEMSTRUCT) -> bool {
    if measure.itemData != 0 {
        let menu = HMENU(measure.itemData as _);
        let (width, text_height) = with_menu_label(menu, measure.itemID, |text| {
            win32::measure_menu_text(hwnd, font, text)
        });
        measure.itemWidth = (px(width) + 2 * px(TEXT_INSET)) as u32;
        let text_height = text_height.unwrap_or(px(18));
        let row_height = (text_height + px(8)).max(px(MIN_ITEM_HEIGHT));
        let (top, bottom) = edge_insets(menu, measure.itemID);
        measure.itemHeight = (row_height - top - bottom).max(1) as u32;
    } else {
        measure.itemWidth = 0;
        measure.itemHeight = if measure.itemID == EDGE_PADDING_ID {
            shapes::menu_selection_vertical_inset()
        } else {
            px(7).max(1)
        } as u32;
    }
    true
}

pub(super) fn draw(theme: &ThemeSurface, font: HGDIOBJ, draw: &DRAWITEMSTRUCT) -> bool {
    let disabled = draw.itemState.0 & (ODS_DISABLED.0 | ODS_GRAYED.0) != 0;
    shapes::fill(draw.hDC, &draw.rcItem, theme.palette.panel);
    let mut rect = draw.rcItem;
    if draw.itemData != 0 {
        let menu = HMENU(draw.hwndItem.0);
        let (top, bottom) = edge_insets(menu, draw.itemID);
        rect.top -= top;
        rect.bottom += bottom;
        return win32::with_saved_dc(draw.hDC, || {
            if !disabled && draw.itemState.0 & ODS_SELECTED.0 != 0 {
                shapes::menu_selection(draw.hDC, rect, &theme.palette);
            }
            let color = if disabled {
                theme.palette.disabled_text
            } else {
                theme.palette.text
            };
            with_menu_label(menu, draw.itemID, |label| {
                drawing::TextPainter::new(draw.hDC, font).wide(
                    label,
                    inset(rect, px(TEXT_INSET), 0),
                    color,
                    drawing::SINGLE_LINE,
                    None,
                )
            });
        });
    }
    if draw.itemID != EDGE_PADDING_ID {
        rect.top += (rect.bottom - rect.top) / 2;
        rect.bottom = rect.top + 1;
        shapes::fill(
            draw.hDC,
            &inset(rect, px(TEXT_INSET), 0),
            theme.palette.border,
        );
    }
    true
}

#[cfg(test)]
mod tests {
    use super::super::{
        constants::ID_REMOVE,
        theme::{UI_FONT_POINTS, UiFont},
        win32::measure_text_width,
    };
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetMenuInfo, GetMenuItemCount, GetMenuItemInfoW,
    };

    #[test]
    fn native_captions_round_trip_across_the_stack_buffer_boundary() {
        for length in [253, 254, 255, 400] {
            let label = "가".repeat(length) + "🎧";
            let menu = create_menu(&[MenuItem::Command(1, &label)], None).unwrap();
            with_menu_label(*menu, 1, |wide| {
                assert!(wide.iter().copied().eq(label.encode_utf16()))
            });
        }
    }

    #[test]
    fn edge_commands_and_tray_status_keep_their_original_row_height_and_text_insets() {
        let panel = theme::panel_brush();
        let font = UiFont::new(UI_FONT_POINTS);
        let long_label = "Alle überwachten Anwendungen vorübergehend pausieren";
        let items = [
            MenuItem::Command(1, "메모 편집"),
            MenuItem::Status(long_label),
            MenuItem::Command(2, "Pause"),
        ];
        let menu = create_menu(&items, Some(panel)).unwrap();
        let measure_item = |id| {
            let mut item = MEASUREITEMSTRUCT {
                itemID: id,
                itemData: (*menu).0 as usize,
                ..Default::default()
            };
            measure(HWND::default(), font.handle(), &mut item);
            item
        };
        let row_height = measure_item(0).itemHeight;
        let inset = shapes::menu_selection_vertical_inset() as u32;
        for (id, label, margin) in [
            (1, "메모 편집", inset),
            (0, long_label, 0),
            (2, "Pause", inset),
        ] {
            let text_width = measure_text_width(HWND::default(), font.handle(), label);
            let size = measure_item(id);
            assert_eq!(size.itemWidth as i32 - px(text_width), 2 * px(TEXT_INSET));
            assert_eq!(size.itemHeight + margin, row_height);
        }
    }

    #[test]
    fn single_item_uses_both_edge_strips_and_separators_need_none() {
        let panel = theme::panel_brush();
        let inset = shapes::menu_selection_vertical_inset();
        let single = [MenuItem::Command(1, "Pause")];
        let separated = [
            MenuItem::Separator,
            MenuItem::Command(1, "Pause"),
            MenuItem::Separator,
        ];
        for (items, expected_insets) in [
            (single.as_slice(), (inset, inset)),
            (separated.as_slice(), (0, 0)),
        ] {
            let menu = create_menu(items, Some(panel)).unwrap();
            assert_eq!(unsafe { GetMenuItemCount(Some(*menu)) }, 3);
            assert_eq!(edge_insets(*menu, 1), expected_insets);
        }
    }

    #[test]
    fn native_menu_keeps_labels_and_commands_with_app_or_system_styling() {
        let items = [
            MenuItem::Status("대기 중"),
            MenuItem::Separator,
            MenuItem::Command(ID_REMOVE, "제거"),
        ];
        let panel = theme::panel_brush();
        for background in [None, Some(panel)] {
            let menu = create_menu(&items, background).unwrap();
            let mut info = MENUINFO {
                cbSize: size_of::<MENUINFO>() as u32,
                fMask: MIM_BACKGROUND | MIM_STYLE,
                ..Default::default()
            };
            unsafe { GetMenuInfo(*menu, &mut info) }.unwrap();
            assert_eq!(info.hbrBack == panel, background.is_some());
            assert_eq!(info.dwStyle.contains(MNS_NOCHECK), background.is_some());
            let count = items.len() as u32 + u32::from(background.is_some());
            assert_eq!(unsafe { GetMenuItemCount(Some(*menu)) }, count as i32);
            if background.is_some() {
                let mut padding = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_FTYPE | MIIM_ID,
                    ..Default::default()
                };
                unsafe { GetMenuItemInfoW(*menu, count - 1, true, &mut padding) }.unwrap();
                assert!(padding.fType.contains(MFT_SEPARATOR | MFT_OWNERDRAW));
                assert_eq!(padding.wID, EDGE_PADDING_ID);
                let mut size = MEASUREITEMSTRUCT {
                    itemID: padding.wID,
                    ..Default::default()
                };
                measure(HWND::default(), HGDIOBJ::default(), &mut size);
                assert_eq!(
                    size.itemHeight,
                    shapes::menu_selection_vertical_inset() as u32
                );
            }
            for (index, item) in items.iter().enumerate() {
                let mut text = [0u16; 16];
                let mut info = MENUITEMINFOW {
                    cbSize: size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_FTYPE | MIIM_STRING | MIIM_ID | MIIM_STATE | MIIM_DATA,
                    dwTypeData: PWSTR(text.as_mut_ptr()),
                    cch: text.len() as u32,
                    ..Default::default()
                };
                unsafe { GetMenuItemInfoW(*menu, index as u32, true, &mut info) }.unwrap();
                if background.is_some()
                    && let Some(label) = item.label()
                {
                    assert_eq!(info.dwItemData, (*menu).0 as usize);
                    assert_eq!(
                        with_menu_label(*menu, info.wID, |text| String::from_utf16_lossy(text)),
                        label
                    );
                }
                assert_eq!(info.fType.contains(MFT_OWNERDRAW), background.is_some());
                assert_eq!(
                    String::from_utf16_lossy(&text[..info.cch as usize]),
                    item.label().unwrap_or("")
                );
                match item {
                    MenuItem::Status(_) => assert!(info.fState.contains(MFS_DISABLED)),
                    MenuItem::Separator | MenuItem::EdgePadding => {
                        assert!(info.fType.contains(MFT_SEPARATOR))
                    }
                    MenuItem::Command(id, _) => assert_eq!(info.wID, *id as u32),
                }
            }
        }
    }
}
