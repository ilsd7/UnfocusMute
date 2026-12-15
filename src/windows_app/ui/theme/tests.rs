use super::palette::rgb;
use super::*;

#[test]
fn high_contrast_reveals_the_native_target_scrollbar_without_moving_the_list() {
    use crate::windows_app::ui::targets::tests::TestList;

    let config = crate::fixtures::config(&["a.exe", "b.exe", "c.exe", "d.exe", "e.exe"]);
    let fixture = TestList::hidden(config, [240, 100]);
    let parent = fixture.window.controls;
    let list = fixture.list;
    let client = win32::client_rect(list).unwrap();
    let bar = &fixture.state.target_view.scrollbar;
    bar.attach(parent, list).unwrap();
    let surface = unsafe { GetDlgItem(Some(parent.hwnd), ID_TARGET_SCROLLBAR) }.unwrap();
    let style = |hwnd| unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    assert_ne!(style(surface) & WS_VISIBLE.0, 0);
    for contrast in [Some(LIGHT_PALETTE), None] {
        HIGH_CONTRAST.set(contrast);
        fixture.send(WM_THEMECHANGED, 0, 0);
        assert_eq!(style(surface) & WS_VISIBLE.0 != 0, contrast.is_none());
        assert_ne!(style(list) & WS_VSCROLL.0, 0);
        assert_eq!(win32::client_rect(list).unwrap(), client);
    }
}

#[test]
fn fixed_dark_theme_repaints_with_each_contrast_palette_and_restores_its_colors() {
    use crate::i18n::Language;
    use crate::windows_app::ui::{drawing::test_draw, preferences::PreferenceForm, win32};
    use windows::Win32::Graphics::Gdi::GetTextColor;
    use windows::Win32::UI::Controls::{ODS_DISABLED, ODS_FLAGS, ODS_FOCUS, ODS_SELECTED};

    let resolved = resolve_theme(ThemePreference::Dark);
    set_active_theme(resolved);
    HIGH_CONTRAST.set(None);
    let mut values = crate::config::Preferences::from(&crate::config::AppConfig::default());
    values.language = Language::En;
    values.theme = ThemePreference::Dark;
    let window = win32::TestWindow::new([0, 0, 100, 32]);
    let controls = window.controls;
    let hwnd = controls.hwnd;
    let mut form =
        PreferenceForm::create(controls, values, &super::super::settings_window::FORM).unwrap();
    let button = controls.button(5, "OK", [0, 0, 100, 32]).unwrap();
    let (bitmap, mut draw) = test_draw(button);
    let (dc, rect) = (draw.hDC, draw.rcItem);
    let font = unsafe { GetStockObject(DEFAULT_GUI_FONT) };

    for seed in [0x00182538, 0x00ece6cd] {
        let color = |index: SYS_COLOR_INDEX| COLORREF(seed ^ (index.0 as u32 * 0x070503));
        let palette = ThemePalette::from_system_colors(color);
        HIGH_CONTRAST.set(Some(palette));
        form.refresh_system_theme(hwnd);
        let surface = &mut form.theme;
        assert!(!surface.refresh_window(hwnd, resolved));
        assert_eq!(surface.resolved, ResolvedTheme::Dark);
        assert_eq!(surface.palette.text, color(COLOR_WINDOWTEXT));
        assert_eq!(surface.palette.link, color(COLOR_HOTLIGHT));
        assert_eq!(
            surface.palette.contrast_row(true, false),
            Some((color(COLOR_HIGHLIGHT), color(COLOR_HIGHLIGHTTEXT)))
        );
        super::super::shapes::fill(dc, &rect, surface.palette.page);
        assert_eq!(bitmap.pixel_at(0, 0), color(COLOR_WINDOW));

        for (state, background, ink) in [
            (ODS_FLAGS(0), COLOR_BTNFACE, COLOR_BTNTEXT),
            (ODS_SELECTED, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT),
            (ODS_FOCUS, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT),
            (ODS_DISABLED, COLOR_WINDOW, COLOR_GRAYTEXT),
        ] {
            draw.itemState = state;
            let active = active_palette();
            assert!(win32::draw_flat_button(&draw, font, &active));
            assert_eq!(bitmap.pixel_at(px(12), rect.bottom / 2), color(background));
            assert_eq!(unsafe { GetTextColor(dc) }, color(ink));
        }
    }
    HIGH_CONTRAST.set(None);
    form.refresh_system_theme(hwnd);
    assert_eq!(form.theme.palette, DARK_PALETTE);
    assert_eq!(form.values.theme, ThemePreference::Dark);
}

#[test]
fn dark_palette_matches_selected_visual_reference() {
    assert_eq!(DARK_PALETTE.page, rgb(19, 19, 19));
    assert_eq!(DARK_PALETTE.panel, rgb(30, 29, 30));
    assert_eq!(DARK_PALETTE.input, DARK_PALETTE.button);
    assert_eq!(DARK_PALETTE.text, rgb(202, 204, 202));
    assert_eq!(DARK_PALETTE.input_placeholder, rgb(176, 176, 176));
    assert_eq!(DARK_PALETTE.checkbox_checked, rgb(111, 159, 234));
}

#[test]
fn status_and_link_text_stay_readable_in_both_themes() {
    fn luminance(color: COLORREF) -> f64 {
        let channel = |shift: u32| {
            let s = f64::from((color.0 >> shift) & 0xff) / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(0) + 0.7152 * channel(8) + 0.0722 * channel(16)
    }
    let check = |fg, bg| {
        let (a, b) = (luminance(fg), luminance(bg));
        let contrast = (a.max(b) + 0.05) / (a.min(b) + 0.05);
        assert!(contrast >= 4.5, "{fg:?} on {bg:?}: {contrast:.2}");
    };
    for p in [LIGHT_PALETTE, DARK_PALETTE] {
        for fill in [p.button, p.button_hover, p.button_pressed] {
            check(p.text, fill);
        }
        check(p.link, p.page);
        check(p.link_hover, p.page);
        for fg in [
            p.status_active,
            p.status_paused,
            p.status_muted,
            p.subtle_text,
        ] {
            for bg in [p.page, p.panel, p.selected_row] {
                check(fg, bg);
            }
        }
    }
}
