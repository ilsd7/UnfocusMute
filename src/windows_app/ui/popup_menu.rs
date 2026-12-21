mod tracking;
use super::prelude::*;
use tracking::MenuTracking;
pub(super) use tracking::{finish_incompatible_menu, init_popup};

use super::geometry::inset;
use super::theme::ThemeSurface;
use super::win32::with_utf16;
use super::{drawing, shapes, theme};
use std::mem::size_of;
use windows::Win32::UI::Controls::{ODS_DISABLED, ODS_GRAYED, ODS_SELECTED};
use windows::core::PWSTR;

const MIN_ITEM_HEIGHT: i32 = 30;
const TEXT_INSET: i32 = 14;
const EDGE_PADDING_ID: u32 = 0xfffe;

#[derive(Clone, Copy)]
pub(super) enum Menu {
    Tray,
    Targets,
}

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

impl Menu {
    fn edge(self) -> shapes::popup::Edge {
        shapes::popup::Edge::Menu(match self {
            Self::Tray => theme::system_px,
            Self::Targets => px,
        })
    }

    pub(super) fn show(
        self,
        parent: HWND,
        point: POINT,
        from_keyboard: bool,
        items: &[MenuItem<'_>],
    ) -> Option<i32> {
        if matches!(self, Self::Targets) && !tracking::can_show_targets(parent) {
            return None;
        }
        let high_contrast = theme::high_contrast_is_enabled_or_unknown();
        let menu = create_menu(items, (!high_contrast).then(theme::panel_brush))?;
        let _tracking = MenuTracking::install(parent, *menu, from_keyboard, self, high_contrast);
        let flags = TRACK_POPUP_MENU_FLAGS(TPM_RIGHTBUTTON.0 | TPM_RETURNCMD.0);
        let selected =
            unsafe { TrackPopupMenu(*menu, flags, point.x, point.y, None, parent, None) };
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

fn edge_insets(menu: HMENU, id: u32, scale: fn(i32) -> i32) -> (i32, i32) {
    let last = unsafe { GetMenuItemCount(Some(menu)) } - 1;
    let inset = |edge, neighbor| {
        if unsafe { GetMenuItemID(menu, edge) } == EDGE_PADDING_ID
            && unsafe { GetMenuItemID(menu, neighbor) } == id
        {
            shapes::menu_selection_vertical_inset(scale)
        } else {
            0
        }
    };
    (inset(0, 1), inset(last, last - 1))
}

pub(super) fn measure(hwnd: HWND, font: HGDIOBJ, measure: &mut MEASUREITEMSTRUCT) -> bool {
    let (font, scale) = tracking::metrics(font);
    if measure.itemData != 0 {
        let menu = HMENU(measure.itemData as _);
        let (width, text_height) = with_menu_label(menu, measure.itemID, |text| {
            win32::measure_menu_text(hwnd, font, text, scale)
        });
        measure.itemWidth = (width + 2 * scale(TEXT_INSET)) as u32;
        let text_height = text_height.unwrap_or(scale(18));
        let row_height = (text_height + scale(8)).max(scale(MIN_ITEM_HEIGHT));
        let (top, bottom) = edge_insets(menu, measure.itemID, scale);
        measure.itemHeight = (row_height - top - bottom).max(1) as u32;
    } else {
        measure.itemWidth = 0;
        measure.itemHeight = if measure.itemID == EDGE_PADDING_ID {
            shapes::menu_selection_vertical_inset(scale)
        } else {
            scale(7).max(1)
        } as u32;
    }
    true
}

pub(super) fn draw(theme: &ThemeSurface, font: HGDIOBJ, draw: &DRAWITEMSTRUCT) -> bool {
    let (font, scale) = tracking::metrics(font);
    let palette = &theme.palette;
    let row = draw.rcItem;
    shapes::fill(draw.hDC, &row, palette.panel);
    if draw.itemData == 0 {
        if draw.itemID != EDGE_PADDING_ID {
            let mut rect = inset(row, scale(TEXT_INSET), 0);
            rect.top += (rect.bottom - rect.top) / 2;
            rect.bottom = rect.top + 1;
            shapes::fill(draw.hDC, &rect, palette.border);
        }
        return true;
    }
    let menu = HMENU(draw.hwndItem.0);
    let (top, bottom) = edge_insets(menu, draw.itemID, scale);
    let mut bounds = row;
    bounds.top -= top;
    bounds.bottom += bottom;
    win32::with_saved_dc(draw.hDC, || {
        // 글자가 여백까지 뻗을 수 있도록 항목 경계에서만 자름
        unsafe {
            let _ = IntersectClipRect(draw.hDC, row.left, row.top, row.right, row.bottom);
        }
        let disabled = draw.itemState.0 & (ODS_DISABLED.0 | ODS_GRAYED.0) != 0;
        if !disabled && draw.itemState.0 & ODS_SELECTED.0 != 0 {
            shapes::menu_selection(draw.hDC, bounds, palette, scale);
        }
        let color = if disabled {
            palette.subtle_text
        } else {
            palette.text
        };
        with_menu_label(menu, draw.itemID, |label| {
            TextPainter::new(draw.hDC, font).wide(
                label,
                inset(bounds, scale(TEXT_INSET), 0),
                color,
                drawing::SINGLE_LINE | DT_NOCLIP,
                Some(pixel_center_y_twice(bounds)),
            );
        });
    })
}

#[cfg(test)]
mod tests {
    use super::super::{
        constants::ID_REMOVE,
        theme::{UI_FONT_POINTS, UiFont},
        win32::measure_text_width,
    };
    use super::*;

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
        let measure_item = |id, font: &UiFont| {
            let mut item = MEASUREITEMSTRUCT {
                itemID: id,
                itemData: (*menu).0 as usize,
                ..Default::default()
            };
            measure(HWND::default(), font.handle(), &mut item);
            item
        };
        let row_height = measure_item(0, &font).itemHeight;
        let inset = shapes::menu_selection_vertical_inset(px) as u32;
        for (id, label, margin) in [
            (1, "메모 편집", inset),
            (0, long_label, 0),
            (2, "Pause", inset),
        ] {
            let text_width = measure_text_width(HWND::default(), font.handle(), label);
            let size = measure_item(id, &font);
            let inner = size.itemWidth as i32 - 2 * px(TEXT_INSET);
            assert_eq!(theme::logical_px_covering(inner), text_width);
            assert_eq!(size.itemHeight + margin, row_height);
        }

        let _tray = MenuTracking::install(HWND::default(), *menu, false, Menu::Tray, false);
        let size = measure_item(1, &font);
        let scale = theme::user_ui_scale();
        theme::set_user_ui_scale(2000);
        let zoomed = measure_item(1, &UiFont::new(UI_FONT_POINTS));
        theme::set_user_ui_scale(scale);
        assert_eq!(size.itemWidth, zoomed.itemWidth);
        assert_eq!(size.itemHeight, zoomed.itemHeight);
    }

    #[test]
    fn single_item_uses_both_edge_strips_and_separators_need_none() {
        let panel = theme::panel_brush();
        let inset = shapes::menu_selection_vertical_inset(px);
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
            assert_eq!(edge_insets(*menu, 1, px), expected_insets);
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
            let padding = background.map(|_| &MenuItem::EdgePadding);
            for (index, item) in items.iter().chain(padding).enumerate() {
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
                    MenuItem::Separator => assert!(info.fType.contains(MFT_SEPARATOR)),
                    MenuItem::EdgePadding => {
                        assert!(info.fType.contains(MFT_SEPARATOR));
                        assert_eq!(info.wID, EDGE_PADDING_ID);
                        let mut size = MEASUREITEMSTRUCT {
                            itemID: info.wID,
                            ..Default::default()
                        };
                        measure(HWND::default(), HGDIOBJ::default(), &mut size);
                        let expected = shapes::menu_selection_vertical_inset(px);
                        assert_eq!(size.itemHeight, expected as u32);
                    }
                    MenuItem::Command(id, _) => assert_eq!(info.wID, *id as u32),
                }
            }
        }
    }
}
