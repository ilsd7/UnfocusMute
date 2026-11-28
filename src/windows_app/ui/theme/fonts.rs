use super::scale::font_pixel_height;
use crate::windows_app::ui::{
    header_text::HeaderFont,
    win32::{DeviceContext, SelectedGdiObject},
};
use std::sync::OnceLock;
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    CLIP_DEFAULT_PRECIS, CreateFontW, DEFAULT_CHARSET, DEFAULT_GUI_FONT, DEFAULT_QUALITY,
    FF_DONTCARE, FW_NORMAL, GetStockObject, GetTextFaceW, HFONT, HGDIOBJ, OUT_DEFAULT_PRECIS,
};
use windows::core::{Owned, PCWSTR, w};

static FLUENT_ICON_FONT_AVAILABLE: OnceLock<bool> = OnceLock::new();

pub(in crate::windows_app::ui) struct Fonts {
    pub(in crate::windows_app::ui) body: HeaderFont,
    pub(in crate::windows_app::ui) list: HeaderFont,
    pub(in crate::windows_app::ui) icon: HeaderFont,
    heights: [i32; 2],
}

impl Fonts {
    pub(in crate::windows_app::ui) fn new() -> Self {
        let heights @ [body, list] = Self::heights();
        Self {
            body: HeaderFont::new(UiFont::new_with_face(body, w!("Segoe UI"))),
            list: HeaderFont::new(UiFont::new_with_face(list, w!("Segoe UI"))),
            icon: HeaderFont::new(UiFont::icon(list)),
            heights,
        }
    }

    pub(in crate::windows_app::ui) fn match_scale(&self) -> bool {
        self.heights == Self::heights()
    }

    fn heights() -> [i32; 2] {
        [UI_FONT_POINTS, UI_FONT_POINTS + 1].map(font_pixel_height)
    }
}

pub(in crate::windows_app::ui) struct UiFont(Owned<HFONT>);

impl UiFont {
    pub(in crate::windows_app::ui) fn new(point_size: i32) -> Self {
        Self::new_with_face(font_pixel_height(point_size), w!("Segoe UI"))
    }

    pub(in crate::windows_app::ui) fn action_icon() -> Self {
        if FLUENT_ICON_FONT_AVAILABLE.get().is_none() {
            // 목록 아이콘과 같은 크기에서 대체 글꼴이 쓰이는지 먼저 확인
            Self::icon(font_pixel_height(UI_FONT_POINTS + 1));
        }
        Self::icon(font_pixel_height(UI_FONT_POINTS + 3))
    }

    fn icon(height: i32) -> Self {
        let known = FLUENT_ICON_FONT_AVAILABLE.get().copied();
        if known != Some(false) {
            let fluent = Self::new_with_face(height, w!("Segoe Fluent Icons"));
            let available = known.unwrap_or_else(|| {
                let available = fluent.selected_face_matches("Segoe Fluent Icons");
                let _ = FLUENT_ICON_FONT_AVAILABLE.set(available);
                available
            });
            if available {
                return fluent;
            }
        }
        Self::new_with_face(height, w!("Segoe MDL2 Assets"))
    }

    fn new_with_face(height: i32, face: PCWSTR) -> Self {
        let font = unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                FW_NORMAL.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                DEFAULT_QUALITY,
                FF_DONTCARE.0 as u32,
                face,
            )
        };
        Self(unsafe { Owned::new(font) })
    }

    pub(in crate::windows_app::ui) fn handle(&self) -> HGDIOBJ {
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

pub(in crate::windows_app::ui) const UI_FONT_POINTS: i32 = 9;
