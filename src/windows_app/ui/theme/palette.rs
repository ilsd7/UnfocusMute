use super::super::prelude::*;

macro_rules! palettes {
    (
        system { $($name:ident = $index:ident),+ $(,)? }
        ink { $selected:ident }
        $($field:ident: $light:expr, $dark:expr, $contrast:ident;)+
    ) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(in super::super) struct ThemePalette {
            contrast_selected_text: Option<COLORREF>,
            $(pub(in super::super) $field: COLORREF,)+
        }

        pub(super) const LIGHT_PALETTE: ThemePalette = ThemePalette {
            contrast_selected_text: None,
            $($field: $light,)+
        };
        pub(super) const DARK_PALETTE: ThemePalette = ThemePalette {
            contrast_selected_text: None,
            $($field: $dark,)+
        };

        impl ThemePalette {
            pub(super) fn from_system_colors(color: impl Fn(SYS_COLOR_INDEX) -> COLORREF) -> Self {
                $(let $name = color($index);)+
                Self {
                    contrast_selected_text: Some($selected),
                    $($field: $contrast,)+
                }
            }
        }
    };
}

const LIGHT_ACCENT: COLORREF = rgb(0, 102, 204);

palettes! {
    system {
        window = COLOR_WINDOW,
        text = COLOR_WINDOWTEXT,
        selected = COLOR_HIGHLIGHT,
        button = COLOR_BTNFACE,
        button_text = COLOR_BTNTEXT,
        link = COLOR_HOTLIGHT,
        disabled = COLOR_GRAYTEXT,
        selected_text = COLOR_HIGHLIGHTTEXT,
    }
    ink { selected_text }

    // 다크 모드 색상은 Zed용 macOS Classic Dark 테마에서 가져옴
    // 역할                 라이트               다크                 고대비
    page:                   rgb(245, 245, 247),  rgb(19, 19, 19),     window;
    panel:                  rgb(255, 255, 255),  rgb(30, 29, 30),     window;
    input:                  rgb(255, 255, 255),  rgb(41, 41, 43),     window;
    border:                 rgb(229, 229, 234),  rgb(64, 64, 64),     text;
    panel_border:           rgb(235, 235, 239),  rgb(51, 51, 53),     text;
    text:                   rgb(48, 50, 52),     rgb(202, 204, 202),  text;
    subtle_text:            rgb(94, 95, 98),     rgb(158, 158, 158),  text;
    input_placeholder:      rgb(82, 82, 86),     rgb(176, 176, 176),  text;
    inline_completion:      rgb(118, 118, 118),  rgb(158, 158, 158),  text;
    status_active:          rgb(62, 122, 89),    rgb(99, 162, 125),   text;
    status_paused:          rgb(141, 104, 43),   rgb(190, 158, 104),  text;
    status_muted:           rgb(183, 74, 82),    rgb(223, 115, 121),  text;
    selected_row:           rgb(244, 244, 246),  rgb(45, 44, 46),     selected;
    disabled_text:          rgb(160, 160, 166),  rgb(116, 116, 116),  disabled;
    button:                 rgb(255, 255, 255),  rgb(41, 41, 43),     button;
    button_pressed:         rgb(221, 221, 226),  rgb(59, 59, 62),     selected;
    menu_selection:         rgb(238, 238, 240),  rgb(59, 59, 62),     selected;
    button_border:          rgb(218, 220, 224),  rgb(64, 64, 64),     button_text;
    focus_border:           LIGHT_ACCENT,        rgb(108, 148, 212),  link;
    button_strong_border:   rgb(135, 137, 140),  rgb(127, 127, 127),   button_text;
    button_disabled:        rgb(250, 250, 252),  rgb(33, 33, 35),     window;
    button_disabled_border: rgb(229, 229, 234),  rgb(54, 54, 54),     disabled;
    scrollbar_thumb:        rgb(144, 144, 144),  rgb(108, 108, 108),  text;
    scrollbar_hover:        rgb(118, 118, 118),  rgb(134, 134, 134),  text;
    scrollbar_pressed:      rgb(94, 94, 94),     rgb(158, 158, 158),  text;
    link:                   LIGHT_ACCENT,        rgb(127, 174, 249),  link;
    link_hover:             rgb(24, 82, 140),    rgb(150, 181, 225),  link;
    checkbox_checked:       LIGHT_ACCENT,        rgb(111, 159, 234),  selected;
}

impl ThemePalette {
    pub(in super::super) fn input_border(&self, focused: bool, hovered: bool) -> COLORREF {
        if self.contrast_selected_text.is_some() {
            self.border
        } else if focused {
            self.focus_border
        } else if hovered {
            mix_colors(self.border, self.text, 1, 5)
        } else {
            self.border
        }
    }

    pub(in super::super) fn contrast_button(
        &self,
        highlighted: bool,
        disabled: bool,
    ) -> Option<(COLORREF, COLORREF)> {
        self.contrast_colors(
            self.page,
            (self.button, self.button_border),
            highlighted,
            disabled,
        )
    }

    pub(in super::super) fn contrast_row(
        &self,
        selected: bool,
        disabled: bool,
    ) -> Option<(COLORREF, COLORREF)> {
        self.contrast_colors(self.panel, (self.panel, self.text), selected, disabled)
    }

    pub(in super::super) fn contrast_link(&self, disabled: bool) -> Option<(COLORREF, COLORREF)> {
        self.contrast_colors(self.page, (self.page, self.link), false, disabled)
    }

    fn contrast_colors(
        &self,
        disabled_background: COLORREF,
        normal: (COLORREF, COLORREF),
        selected: bool,
        disabled: bool,
    ) -> Option<(COLORREF, COLORREF)> {
        let selected_text = self.contrast_selected_text?;
        Some(if disabled {
            (disabled_background, self.disabled_text)
        } else if selected {
            (self.selected_row, selected_text)
        } else {
            normal
        })
    }
}

pub(in super::super) fn mix_colors(a: COLORREF, b: COLORREF, weight: u32, total: u32) -> COLORREF {
    let a = a.0.to_le_bytes();
    let b = b.0.to_le_bytes();
    COLORREF(u32::from_le_bytes(std::array::from_fn(|i| {
        let channel = u32::from(a[i]) * (total - weight) + u32::from(b[i]) * weight;
        ((channel + total / 2) / total) as u8
    })))
}

const fn rgb(red: u8, green: u8, blue: u8) -> COLORREF {
    COLORREF((red as u32) | ((green as u32) << 8) | ((blue as u32) << 16))
}
