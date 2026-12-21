mod fonts;
mod palette;
mod scale;
use super::prelude::*;
#[cfg(test)]
mod tests;

pub(super) use fonts::{Fonts, UI_FONT_POINTS, UiFont};
pub(super) use palette::{ThemePalette, mix_colors};
pub(super) use scale::{
    logical_px_covering, logical_span_covering, pixel_scale, px, set_user_ui_scale, system_px,
    user_ui_scale,
};

use self::palette::{DARK_PALETTE, LIGHT_PALETTE};
use crate::config::ThemePreference;
use std::cell::Cell;
use std::ffi::c_void;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Graphics::Dwm::DWMWA_USE_IMMERSIVE_DARK_MODE;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::UI::Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW};
use windows::Win32::UI::Controls::SetWindowTheme;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Surface {
    Page,
    Panel,
    Toolbar,
}

impl Surface {
    pub(super) fn background(self, palette: &ThemePalette) -> COLORREF {
        match self {
            Self::Page | Self::Toolbar => palette.page,
            Self::Panel => palette.panel,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ResolvedTheme {
    Light,
    Dark,
}

impl ResolvedTheme {
    pub(super) fn palette(self) -> ThemePalette {
        match self {
            Self::Light => LIGHT_PALETTE,
            Self::Dark => DARK_PALETTE,
        }
    }

    pub(super) fn toggled(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    pub(super) fn preference(self) -> ThemePreference {
        match self {
            Self::Light => ThemePreference::Light,
            Self::Dark => ThemePreference::Dark,
        }
    }

    pub(super) fn action_glyph(self) -> &'static str {
        match self {
            Self::Light => "\u{e708}",
            Self::Dark => "\u{e706}",
        }
    }
}

pub(super) const SETTINGS_ICON_GLYPH: &str = "\u{e713}";

pub(super) fn resolve_theme(preference: ThemePreference) -> ResolvedTheme {
    match preference {
        ThemePreference::System if system_uses_dark_theme() => ResolvedTheme::Dark,
        ThemePreference::Dark => ResolvedTheme::Dark,
        ThemePreference::System | ThemePreference::Light => ResolvedTheme::Light,
    }
}

pub(super) fn set_active_theme(theme: ResolvedTheme) {
    ACTIVE_THEME.set(theme);
}

pub(super) fn active_theme() -> ResolvedTheme {
    ACTIVE_THEME.get()
}

pub(super) fn active_palette() -> ThemePalette {
    HIGH_CONTRAST
        .get()
        .unwrap_or_else(|| active_theme().palette())
}

pub(super) fn panel_brush() -> HBRUSH {
    if high_contrast_is_enabled_or_unknown() {
        return unsafe { GetSysColorBrush(COLOR_WINDOW) };
    }
    thread_local! {
        static LIGHT: Owned<HBRUSH> = solid_brush(LIGHT_PALETTE.panel);
        static DARK: Owned<HBRUSH> = solid_brush(DARK_PALETTE.panel);
    }
    match active_theme() {
        ResolvedTheme::Light => LIGHT.with(|brush| **brush),
        ResolvedTheme::Dark => DARK.with(|brush| **brush),
    }
}

pub(super) fn apply_window_theme(hwnd: HWND) {
    win32::set_dwm_u32(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        use_native_dark_mode().into(),
    );
}

pub(super) fn apply_native_control_theme(hwnd: HWND) {
    let theme = if use_native_dark_mode() {
        w!("DarkMode_Explorer")
    } else {
        PCWSTR::null()
    };
    // SetWindowTheme이 같은 창에 동기로 보내는 WM_THEMECHANGED는 시스템 설정 변경이 아님
    let previous = APPLYING_THEME.replace(hwnd);
    let _ = unsafe { SetWindowTheme(hwnd, theme, PCWSTR::null()) };
    APPLYING_THEME.set(previous);
}

fn use_native_dark_mode() -> bool {
    active_theme() == ResolvedTheme::Dark && !high_contrast_is_enabled_or_unknown()
}

thread_local! {
    static APPLYING_THEME: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
    static ACTIVE_THEME: Cell<ResolvedTheme> = const { Cell::new(ResolvedTheme::Light) };
    static POPUP_SHADOWS: Cell<bool> = const { Cell::new(false) };
    static HIGH_CONTRAST: Cell<Option<ThemePalette>> = const { Cell::new(None) };
}

pub(super) fn effect_enabled(action: SYSTEM_PARAMETERS_INFO_ACTION) -> bool {
    let mut enabled = BOOL(0);
    unsafe {
        SystemParametersInfoW(
            action,
            0,
            Some((&raw mut enabled).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
            && enabled.as_bool()
    }
}

pub(super) fn theme_changed(hwnd: HWND, message: u32) -> bool {
    if !matches!(
        message,
        WM_SYSCOLORCHANGE | WM_SETTINGCHANGE | WM_THEMECHANGED
    ) {
        return false;
    }
    if message != WM_THEMECHANGED || APPLYING_THEME.get() != hwnd {
        refresh_visual_settings();
    }
    true
}

pub(super) fn refresh_visual_settings() {
    HIGH_CONTRAST.set(query_high_contrast());
    POPUP_SHADOWS.set(effect_enabled(SPI_GETDROPSHADOW));
}

pub(super) fn popup_shadows_enabled() -> bool {
    POPUP_SHADOWS.get()
}

pub(super) fn high_contrast_is_enabled_or_unknown() -> bool {
    HIGH_CONTRAST.get().is_some()
}

fn query_high_contrast() -> Option<ThemePalette> {
    let mut high_contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    let result = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            high_contrast.cbSize,
            Some((&mut high_contrast as *mut HIGHCONTRASTW).cast::<c_void>()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    // 대비 상태를 확인할 수 없을 때도 기본 컨트롤과 같은 Windows 색을 사용
    (result.is_err() || high_contrast.dwFlags.contains(HCF_HIGHCONTRASTON))
        .then(|| ThemePalette::from_system_colors(|index| unsafe { COLORREF(GetSysColor(index)) }))
}

fn system_uses_dark_theme() -> bool {
    let mut light = 1u32;
    let mut size = size_of::<u32>() as u32;
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut light).cast()),
            Some(&mut size),
        )
    };
    result == ERROR_SUCCESS && size == size_of::<u32>() as u32 && light == 0
}

fn solid_brush(color: COLORREF) -> Owned<HBRUSH> {
    unsafe { Owned::new(CreateSolidBrush(color)) }
}

pub(super) struct ThemeSurface {
    pub(super) resolved: ResolvedTheme,
    pub(super) palette: ThemePalette,
}

impl ThemeSurface {
    pub(super) fn current() -> Self {
        Self {
            resolved: active_theme(),
            palette: active_palette(),
        }
    }

    pub(super) fn refresh_window(&mut self, hwnd: HWND, resolved: ResolvedTheme) -> bool {
        set_active_theme(resolved);
        let current = Self::current();
        if self.resolved == current.resolved && self.palette == current.palette {
            return false;
        }
        *self = current;
        apply_window_theme(hwnd);
        true
    }
}
