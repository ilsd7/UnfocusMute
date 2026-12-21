mod native;
use super::drawing::SINGLE_LINE;
use super::popup_list::{self as list_popup, PopupKind};
use super::prelude::*;
use super::shapes;
pub(super) use super::theme::Surface;
use super::theme::apply_native_control_theme;
use super::win32::{
    center_control_vertically, invalidate_control, place_control_on_top, storage_bytes_hint,
};
use native::popup_list;
pub(super) use native::{activate_with_key, dropped};
use std::cell::Cell;
use windows::Win32::UI::Controls::CB_SETMINVISIBLE;

#[derive(Clone, Copy)]
pub(super) struct ChoiceComboIds {
    pub(super) frame: i32,
    pub(super) combo: i32,
}

impl Surface {
    fn text_insets(self) -> (i32, i32) {
        if self == Self::Toolbar {
            (5, 19)
        } else {
            (8, ICON_BUTTON_SIZE)
        }
    }

    pub(super) fn field_width(self, text_width: i32) -> i32 {
        let (left, right) = self.text_insets();
        // 양쪽 여백의 반올림 오차와 글자 폭 밖으로 뻗는 획을 위한 여유
        text_width + left + right + 3
    }

    pub(super) fn choice_text_rect(self, rect: RECT) -> RECT {
        let (left, right) = self.text_insets();
        edges(
            rect.left + px(left),
            rect.top,
            rect.right - px(right),
            rect.bottom,
        )
    }

    fn arrow_offset(self) -> i32 {
        px((self.text_insets().1 + 1) / 2)
    }

    fn arrow_width(self) -> i32 {
        if self == Self::Toolbar {
            px(7).max(5)
        } else {
            shapes::arrow_width()
        }
    }

    fn draw_choice_arrow(self, dc: HDC, rect: RECT, open: bool, bg: COLORREF, ink: COLORREF) {
        let slot = RECT {
            left: rect.right - 2 * self.arrow_offset(),
            ..rect
        };
        shapes::chevron(dc, slot, self.arrow_width(), open, bg, ink);
    }
}

pub(super) fn toolbar_arrow_inset() -> i32 {
    Surface::Toolbar.arrow_offset() - (Surface::Toolbar.arrow_width() + 1) / 2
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
    labels: &'static [&'static str],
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
            labels: &[],
            selected,
            selection_at_open: None,
            tracking_bounds: Cell::new(None),
        }
    }

    pub(super) fn create(
        controls: ControlParent,
        font: HGDIOBJ,
        ids: ChoiceComboIds,
        bounds: [i32; 4],
        surface: Surface,
        labels: &'static [&'static str],
        selected: usize,
    ) -> Result<Self> {
        let frame = controls.create(win32::LABEL, "", SS_OWNERDRAW_STYLE, bounds, ids.frame)?;
        let combo = controls.create(
            win32::COMBO,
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
        picker.set_font(font, true);
        picker.set_items(labels, selected);
        // 서브클래스에는 같은 부모에 속한 프레임의 HWND만 보관
        native::install(combo, frame, surface)?;
        // SS_NOTIFY 없는 STATIC은 앞에 그려도 마우스 입력을 아래 콤보로 통과시킴
        let _ = place_control_on_top(frame);
        picker.layout(bounds);
        Ok(picker)
    }

    pub(super) fn set_accessible_name(&self, name: &str) {
        win32::set_accessible_name(self.combo, name);
    }

    pub(super) fn dropped(&self) -> bool {
        dropped(self.combo)
    }

    pub(super) fn layout(&self, bounds: [i32; 4]) {
        win32::move_logical(self.frame, bounds, false);
        invalidate_control(self.frame);
        if self.surface == Surface::Toolbar && self.dropped() {
            self.tracking_bounds.set(Some(bounds));
            win32::move_logical(self.combo, bounds, false);
        } else {
            self.layout_native(bounds);
        }
    }

    fn layout_native(&self, [x, y, width, height]: [i32; 4]) {
        let send_combo = |message, wp, lp| unsafe { win32::send(self.combo, message, wp, lp).0 };
        let row = send_combo(CB_GETITEMHEIGHT, 0, 0).max(1) as i32;
        let drop_height =
            height + super::theme::logical_px_covering(row * self.labels.len() as i32) + 2;
        win32::move_logical(self.combo, [x, y, width, drop_height], false);
        if self.surface == Surface::Toolbar {
            let font = HGDIOBJ(send_combo(WM_GETFONT, 0, 0) as _);
            let list_width =
                widest_label(self.combo, font, self.labels) + 2 * list_popup::ROW_TEXT_MARGIN + 3;
            send_combo(CB_SETDROPPEDWIDTH, px(list_width) as usize, 0);
        }
        if let Some(native) = win32::window_rect(self.combo)
            && let Some(frame) = win32::window_rect(self.frame)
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
        let disabled = !unsafe { IsWindowEnabled(self.combo) }.as_bool();
        let open = !disabled && self.dropped();
        let focused = unsafe { GetFocus() } == self.combo && win32::show_focus_cues(self.combo);
        let outlined = focused || open;
        let always_framed = self.surface != Surface::Toolbar;
        let highlighted =
            !disabled && (outlined || win32::control_is_hovered(self.combo, self.frame));
        let contrast = palette.contrast_button(highlighted, disabled);
        let (background, border, text, arrow) = if let Some((bg, ink)) = contrast {
            (bg, ink, ink, ink)
        } else if disabled {
            (
                palette.button_disabled,
                palette.button_disabled_border,
                palette.disabled_text,
                palette.disabled_text,
            )
        } else {
            let hover = always_framed && highlighted && !outlined;
            let border = palette.input_border(outlined, hover);
            let arrow = if hover {
                palette.text
            } else {
                palette.subtle_text
            };
            (palette.input, border, palette.text, arrow)
        };
        let rect = draw.rcItem;
        let surface = self.surface.background(palette);
        let arrow_bg = if always_framed || highlighted || contrast.is_some() {
            shapes::control_frame(draw.hDC, rect, surface, background, border);
            background
        } else {
            shapes::fill(draw.hDC, &rect, surface);
            surface
        };
        TextPainter::new(draw.hDC, font).text(
            label,
            self.surface.choice_text_rect(rect),
            text,
            SINGLE_LINE,
            Some(pixel_center_y_twice(rect)),
        );
        self.surface
            .draw_choice_arrow(draw.hDC, rect, open, arrow_bg, arrow);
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
        win32::set_font(self.combo, font, redraw);
        NativeItems::Combo(self.combo).set_row_height(list_popup::row_height(self.combo, font));
        if !redraw
            && self.dropped()
            && let Some(list) = popup_list(self.combo)
        {
            list_popup::redraw_list(list);
        }
    }

    pub(super) fn set_items(&mut self, labels: &'static [&'static str], selected: usize) {
        let items = NativeItems::Combo(self.combo);
        let selection_changed = self.selected != selected;
        if self.labels != labels {
            let storage_bytes = labels.iter().map(|label| storage_bytes_hint(label)).sum();
            items.reset_with_capacity(labels.len(), storage_bytes);
            for &label in labels {
                items.add(label);
            }
            self.labels = labels;
            unsafe { win32::send(self.combo, CB_SETMINVISIBLE, labels.len(), 0) };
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

#[cfg(test)]
#[test]
fn toolbar_arrow_is_smaller_than_the_standard_choice_arrow_in_both_directions() {
    use super::memory_bitmap::MemoryBitmap;

    let original = super::theme::user_ui_scale();
    for scale in [1000, 1250, 1499, 1500, 1750, 3000] {
        super::theme::set_user_ui_scale(scale);
        let (w, h) = (px(36), px(32));
        let mut bitmap = MemoryBitmap::for_test(w, h * 2);
        for surface in [Surface::Toolbar, Surface::Page] {
            bitmap.pixels().fill(0);
            for (top, open) in [(0, false), (h, true)] {
                let area = edges(0, top, w, top + h);
                surface.draw_choice_arrow(bitmap.dc(), area, open, COLORREF(0), COLORREF(0xffffff));
            }
            let (down, up) = bitmap.pixels().split_at((w * h) as usize);
            assert!(
                down.chunks_exact(w as usize)
                    .eq(up.rchunks_exact(w as usize))
            );
            let width = w as usize;
            let (left, right) =
                super::drawing::ink_columns(down, width, width, |p| p != 0).unwrap();
            let (left, right) = (left as i32, right as i32 + 1);
            assert_eq!(right - left, surface.arrow_width());
            if surface == Surface::Toolbar {
                assert_eq!(w - right, toolbar_arrow_inset());
                assert!(right - left < Surface::Page.arrow_width());
            }
        }
    }
    super::theme::set_user_ui_scale(original);
}

#[cfg(test)]
#[test]
fn only_the_idle_toolbar_choice_is_borderless() {
    use super::{drawing::test_draw, theme::ResolvedTheme};

    let parent = win32::TestWindow::hidden([0; 4]);
    let bounds = [0, 0, px(100), px(32)];
    let frame = parent.child(win32::LABEL, SS_OWNERDRAW_STYLE, bounds);
    let combo = parent.child(win32::COMBO, WINDOW_STYLE(CBS_DROPDOWNLIST as u32), bounds);
    let (mut bitmap, draw) = test_draw(frame);
    let rect = draw.rcItem;
    let font = unsafe { GetStockObject(DEFAULT_GUI_FONT) };
    for mode in [ResolvedTheme::Dark, ResolvedTheme::Light] {
        let mut palette = mode.palette();
        palette.subtle_text = palette.page;
        for surface in [Surface::Toolbar, Surface::Panel, Surface::Page] {
            let choice = ChoiceCombo::from_controls(frame, combo, surface, 0);
            for hover in [false, true, false] {
                win32::set_hover_feedback(combo, frame, hover);
                assert!(choice.draw(&draw, font, &palette));
                let (x, y) = (rect.right / 2, rect.bottom / 2);
                if surface == Surface::Toolbar && !hover {
                    let page = dib_pixel(palette.page);
                    assert!(bitmap.pixels().iter().all(|&pixel| pixel == page));
                    continue;
                }
                let edge = palette.input_border(false, hover && surface != Surface::Toolbar);
                assert_eq!(bitmap.pixel_at(x, y), palette.input);
                assert_eq!(bitmap.pixel_at(x, 0), edge);
                assert_eq!(bitmap.pixel_at(0, y), edge);
            }
        }
    }
}
