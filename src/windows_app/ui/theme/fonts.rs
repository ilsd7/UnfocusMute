use super::super::prelude::*;
use super::scale::font_pixel_height;
use crate::windows_app::ui::{
    header_text::HeaderFont,
    win32::{DeviceContext, SelectedGdiObject},
};
use std::sync::OnceLock;

static FLUENT_ICON_FONT_AVAILABLE: OnceLock<bool> = OnceLock::new();

pub(in super::super) struct Fonts {
    pub(in super::super) body: HeaderFont,
    pub(in super::super) list: HeaderFont,
    pub(in super::super) app_name: UiFont,
    pub(in super::super) icon: HeaderFont,
    heights: [i32; 2],
}

impl Fonts {
    pub(in super::super) fn new() -> Self {
        let heights @ [body, list] = Self::heights();
        Self {
            body: HeaderFont::new(UiFont::new_with_face(body, "Segoe UI")),
            list: HeaderFont::new(UiFont::new_with_face(list, "Segoe UI")),
            app_name: UiFont::with_weight(list, "Segoe UI", FW_SEMIBOLD),
            icon: HeaderFont::new(UiFont::icon(list)),
            heights,
        }
    }

    pub(in super::super) fn match_scale(&self) -> bool {
        self.heights == Self::heights()
    }

    fn heights() -> [i32; 2] {
        [UI_FONT_POINTS, UI_FONT_POINTS + 1].map(font_pixel_height)
    }
}

pub(in super::super) struct UiFont(Owned<HFONT>);

impl UiFont {
    pub(in super::super) fn new(point_size: i32) -> Self {
        Self::new_with_face(font_pixel_height(point_size), "Segoe UI")
    }

    pub(in super::super) fn action_icon() -> Self {
        if FLUENT_ICON_FONT_AVAILABLE.get().is_none() {
            // 목록 아이콘과 같은 크기에서 대체 글꼴이 쓰이는지 먼저 확인
            Self::icon(font_pixel_height(UI_FONT_POINTS + 1));
        }
        Self::icon(font_pixel_height(UI_FONT_POINTS + 3))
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
