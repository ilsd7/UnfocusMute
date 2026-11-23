mod native;
use super::constants::SS_OWNERDRAW_STYLE;
use super::drawing::{SINGLE_LINE, TextPainter};
use super::geometry::{edges, point};
use super::popup_list::{self as list_popup, PopupKind};
use super::shapes;
use super::theme::{ThemePalette, apply_native_control_theme, px};
use super::win32::{ChildClass, ControlParent};
use super::win32::{
    NativeItems, center_control_vertically, invalidate_control, place_control_on_top,
    storage_bytes_hint,
};
use crate::windows_app::error::{Context, Result};
use native::popup_list;
pub(super) use native::{activate_with_key, dropped};
use std::cell::Cell;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{HGDIOBJ, PS_INSIDEFRAME};
use windows::Win32::UI::Controls::{CB_SETMINVISIBLE, DRAWITEMSTRUCT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, IsWindowEnabled};
use windows::Win32::UI::WindowsAndMessaging::{
    CBS_DROPDOWNLIST, CBS_HASSTRINGS, CBS_OWNERDRAWFIXED, SWP_NOSIZE, WINDOW_STYLE, WS_TABSTOP,
};

#[derive(Clone, Copy)]
pub(super) struct ChoiceComboIds {
    pub(super) frame: i32,
    pub(super) combo: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Surface {
    Page,
    Panel,
    Toolbar,
}

impl Surface {
    fn text_insets(self) -> (i32, i32) {
        if self == Self::Toolbar {
            (3, 17)
        } else {
            (8, 24)
        }
    }

    pub(super) fn field_width(self, text_width: i32) -> i32 {
        let (left, right) = self.text_insets();
        let slack = if self == Self::Toolbar { 1 } else { 3 };
        text_width + left + right + slack
    }
}

pub(super) fn widest_label(hwnd: HWND, font: HGDIOBJ, labels: &[&str]) -> i32 {
    let measure = super::win32::TextMeasure::new(hwnd, font);
    labels
        .iter()
        .map(|text| measure.width(text))
        .max()
        .unwrap_or(0)
}

/// 키보드 탐색과 접근성은 Windows 콤보 상자에 맡기고, 선택된 값과 펼친 목록의 항목은 직접 그림
pub(super) struct ChoiceCombo {
    frame: HWND,
    combo: HWND,
    surface: Surface,
    labels: Vec<&'static str>,
    selected: usize,
    selection_at_open: Option<usize>,
    tracking_bounds: Cell<Option<[i32; 4]>>,
}

impl ChoiceCombo {
    pub(super) fn from_controls(
        frame: HWND,
        combo: HWND,
        surface: Surface,
        selected: usize,
    ) -> Self {
        Self {
            frame,
            combo,
            surface,
            labels: Vec::new(),
            selected,
            selection_at_open: None,
            tracking_bounds: Cell::new(None),
        }
    }

    pub(super) unsafe fn create(
        controls: ControlParent,
        font: HGDIOBJ,
        ids: ChoiceComboIds,
        bounds: [i32; 4],
        surface: Surface,
        labels: &[&'static str],
        selected: usize,
    ) -> Result<Self> {
        let frame =
            controls.create(ChildClass::Label, "", SS_OWNERDRAW_STYLE, bounds, ids.frame)?;
        let combo = controls.create(
            ChildClass::ComboBox,
            "",
            WS_TABSTOP
                | WINDOW_STYLE((CBS_DROPDOWNLIST | CBS_OWNERDRAWFIXED | CBS_HASSTRINGS) as u32),
            bounds,
            ids.combo,
        )?;
        let mut picker = Self::from_controls(frame, combo, surface, selected);
        let list = popup_list(combo).context("find choice popup list")?;
        list_popup::install(list, frame, PopupKind::NativeCombo)?;
        picker.apply_native_theme();
        unsafe {
            picker.set_font(font, true);
            picker.set_items(labels, selected);
            native::install(combo, frame, surface)?;
            // SS_NOTIFY 없는 STATIC은 앞에 그려도 마우스 입력을 아래 콤보로 통과시킴
            let _ = place_control_on_top(frame);
            picker.layout(bounds);
        }
        Ok(picker)
    }

    pub(super) fn set_accessible_name(&self, name: &str) {
        super::win32::set_accessible_name(self.combo, name);
    }

    pub(super) fn dropped(&self) -> bool {
        dropped(self.combo)
    }

    pub(super) fn layout(&self, bounds: [i32; 4]) {
        super::win32::move_logical(self.frame, bounds, false);
        invalidate_control(self.frame);
        if self.surface == Surface::Toolbar && self.dropped() {
            self.tracking_bounds.set(Some(bounds));
            super::win32::move_logical(self.combo, bounds, false);
        } else {
            self.layout_native(bounds);
        }
    }

    fn layout_native(&self, [x, y, width, height]: [i32; 4]) {
        use windows::Win32::UI::WindowsAndMessaging::{
            CB_GETITEMHEIGHT, CB_SETDROPPEDWIDTH, CB_SETITEMHEIGHT, WM_GETFONT,
        };
        let send_combo =
            |message, wp, lp| unsafe { super::win32::send(self.combo, message, wp, lp).0 };
        let row = send_combo(CB_GETITEMHEIGHT, 0, 0).max(1) as i32;
        let drop_height =
            height + super::theme::logical_px_covering(row * self.labels.len() as i32) + 2;
        super::win32::move_logical(self.combo, [x, y, width, drop_height], false);
        if self.surface == Surface::Toolbar {
            let font = HGDIOBJ(send_combo(WM_GETFONT, 0, 0) as _);
            let list_width =
                widest_label(self.combo, font, &self.labels) + 2 * list_popup::ROW_TEXT_MARGIN + 3;
            send_combo(CB_SETDROPPEDWIDTH, px(list_width) as usize, 0);
        }
        if let Some(native) = super::win32::window_rect(self.combo)
            && let Some(frame) = super::win32::window_rect(self.frame)
        {
            let delta = (frame.bottom - frame.top) - (native.bottom - native.top);
            let current = send_combo(CB_GETITEMHEIGHT, usize::MAX, 0);
            if delta != 0 && current > 0 {
                send_combo(
                    CB_SETITEMHEIGHT,
                    usize::MAX,
                    (current + delta as isize).max(1),
                );
            }
        }
    }

    pub(super) fn center_display_vertically(
        &self,
        parent: HWND,
        center_twice: i32,
        preferred_frame_height: i32,
    ) {
        let Some(origin) =
            center_control_vertically(parent, self.frame, center_twice, preferred_frame_height)
        else {
            return;
        };
        let _ = super::geometry::position_pixels(
            self.combo,
            [origin.x, origin.y, 0, 0],
            None,
            SWP_NOSIZE,
        );
    }

    pub(super) fn draw(
        &self,
        draw: &DRAWITEMSTRUCT,
        font: HGDIOBJ,
        palette: &ThemePalette,
    ) -> bool {
        if draw.hwndItem != self.frame {
            return false;
        }
        let label = self.labels.get(self.selected).copied().unwrap_or_default();
        let host_background = if self.surface == Surface::Panel {
            palette.panel
        } else {
            palette.page
        };
        let quiet = self.surface == Surface::Toolbar;
        let open = self.dropped();
        let focused = unsafe { GetFocus() } == self.combo;
        let hovered_or_open = super::win32::control_is_hovered(self.combo) || open;
        let highlighted = hovered_or_open || focused;
        let contrast = palette.contrast_button(
            highlighted,
            !unsafe { IsWindowEnabled(self.combo) }.as_bool(),
        );
        let framed = !quiet || highlighted || contrast.is_some();
        let background = if hovered_or_open {
            palette.button_hover
        } else {
            palette.input
        };
        let border = if focused || open {
            palette.link
        } else {
            palette.border
        };
        let text = if framed {
            palette.text
        } else {
            palette.subtle_text
        };
        let (background, border, text, arrow) = contrast.map_or(
            (background, border, text, palette.subtle_text),
            |(bg, ink)| (bg, ink, ink, ink),
        );
        let rect = draw.rcItem;
        shapes::fill(draw.hDC, &rect, host_background);
        if framed {
            shapes::rounded(draw.hDC, rect, px(12), background, border, PS_INSIDEFRAME);
        }
        let (left, right) = self.surface.text_insets();
        let text_rect = edges(
            rect.left + px(left),
            rect.top,
            rect.right - px(right),
            rect.bottom,
        );
        TextPainter::new(draw.hDC, font).text(
            label,
            text_rect,
            text,
            SINGLE_LINE,
            Some(rect.top + rect.bottom - 1),
        );
        let center = point(
            rect.right - px(if quiet { 8 } else { 11 }),
            (rect.top + rect.bottom) / 2,
        );
        shapes::disclosure_chevron(draw.hDC, center, open, arrow);
        true
    }

    pub(super) fn apply_native_theme(&self) {
        apply_native_control_theme(self.combo);
        if let Some(list) = popup_list(self.combo) {
            apply_native_control_theme(list);
        }
        let _ = invalidate_control(self.frame);
    }

    pub(super) fn set_font(&self, font: HGDIOBJ, redraw: bool) {
        super::win32::set_font(self.combo, font, redraw);
        NativeItems::Combo(self.combo).set_row_height(list_popup::row_height(self.combo, font));
        if !redraw
            && self.dropped()
            && let Some(list) = popup_list(self.combo)
        {
            list_popup::redraw_list(list);
        }
    }

    pub(super) fn set_items(&mut self, labels: &[&'static str], selected: usize) {
        let items = NativeItems::Combo(self.combo);
        let selection_changed = self.selected != selected;
        if self.labels != labels {
            let storage_bytes = labels.iter().map(|label| storage_bytes_hint(label)).sum();
            items.reset_with_capacity(labels.len(), storage_bytes);
            for &label in labels {
                items.add(label);
            }
            self.labels.clear();
            self.labels.extend_from_slice(labels);
            unsafe { super::win32::send(self.combo, CB_SETMINVISIBLE, labels.len(), 0) };
        } else if !selection_changed {
            return;
        }
        if selection_changed && let Some(original) = &mut self.selection_at_open {
            // 목록을 펼친 사이 설정이 바뀌면 Esc로 돌아갈 값도 함께 갱신
            *original = selected;
        }
        self.selected = selected;
        items.select(Some(selected));
        invalidate_control(self.frame);
    }
}
