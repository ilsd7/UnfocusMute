use super::super::prelude::*;
use super::scale::font_pixel_height;
use crate::windows_app::ui::win32::{DeviceContext, SelectedGdiObject};
use std::sync::OnceLock;

const ACTION_ICON_POINTS: i32 = UI_FONT_POINTS + 3;
static FLUENT_ICON_FONT_AVAILABLE: OnceLock<bool> = OnceLock::new();

pub(in super::super) struct Fonts {
    pub(in super::super) body: UiFont,
    pub(in super::super) list: UiFont,
    pub(in super::super) app_name: UiFont,
    pub(in super::super) icon: UiFont,
    heights: [i32; 3],
}

impl Fonts {
    pub(in super::super) fn new() -> Self {
        let heights @ [body, list, icon] = Self::heights();
        Self {
            body: UiFont::new_with_face(body, "Segoe UI"),
            list: UiFont::new_with_face(list, "Segoe UI"),
            app_name: UiFont::with_weight(list, "Segoe UI", FW_SEMIBOLD),
            icon: UiFont::icon(icon),
            heights,
        }
    }

    pub(in super::super) fn match_scale(&self) -> bool {
        self.heights == Self::heights()
    }

    fn heights() -> [i32; 3] {
        [UI_FONT_POINTS, UI_FONT_POINTS + 1, ACTION_ICON_POINTS]
            .map(|size| font_pixel_height(size, px))
    }
}

pub(in super::super) struct UiFont(Owned<HFONT>);

impl Drop for UiFont {
    fn drop(&mut self) {
        TextPainter::forget_font(self.handle());
    }
}

impl UiFont {
    pub(in super::super) fn new(point_size: i32) -> Self {
        Self::new_with_face(font_pixel_height(point_size, px), "Segoe UI")
    }

    pub(in super::super) fn tray_menu() -> Self {
        Self::new_with_face(
            font_pixel_height(UI_FONT_POINTS, super::system_px),
            "Segoe UI",
        )
    }

    pub(in super::super) fn action_icon() -> Self {
        Self::icon(font_pixel_height(ACTION_ICON_POINTS, px))
    }

    fn icon(height: i32) -> Self {
        const FLUENT: &str = "Segoe Fluent Icons";
        if FLUENT_ICON_FONT_AVAILABLE.get() != Some(&false) {
            let font = Self::new_with_face(height, FLUENT);
            if *FLUENT_ICON_FONT_AVAILABLE.get_or_init(|| font.selected_face_matches(FLUENT)) {
                return font;
            }
        }
        Self::new_with_face(height, "Segoe MDL2 Assets")
    }

    fn new_with_face(height: i32, face: &str) -> Self {
        Self::with_weight(height, face, FW_NORMAL)
    }

    fn with_weight(height: i32, face: &str, weight: FONT_WEIGHT) -> Self {
        let descriptor = LOGFONTW {
            lfHeight: height,
            lfWeight: weight.0 as i32,
            lfCharSet: DEFAULT_CHARSET,
            lfFaceName: win32::wide_fixed(face),
            ..Default::default()
        };
        Self(unsafe { Owned::new(CreateFontIndirectW(&descriptor)) })
    }

    pub(in super::super) fn handle(&self) -> HGDIOBJ {
        if self.0.is_invalid() {
            unsafe { GetStockObject(DEFAULT_GUI_FONT) }
        } else {
            (*self.0).into()
        }
    }

    fn selected_face_matches(&self, expected: &str) -> bool {
        let Some(dc) = DeviceContext::client(HWND::default()) else {
            return false;
        };
        let _font = SelectedGdiObject::select(dc.handle(), self.handle());
        let mut face = [0u16; 32];
        (unsafe { GetTextFaceW(dc.handle(), Some(&mut face)) }) > 0
            && String::from_utf16_lossy(face.split(|&unit| unit == 0).next().unwrap())
                .eq_ignore_ascii_case(expected)
    }
}

pub(in super::super) const UI_FONT_POINTS: i32 = 9;
