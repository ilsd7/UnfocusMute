use super::super::win32::{
    Command, ControlParent, is_checked, set_checkbox, set_rtl_reading, set_text,
};
use crate::config::{PreferenceUpdate, Preferences};
use crate::i18n::{Language, Strings};
use crate::windows_app::error::Result;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::BN_CLICKED;

#[derive(Default)]
pub(in crate::windows_app::ui) struct BehaviorChecks {
    pub(in crate::windows_app::ui) handles: [HWND; 3],
}

impl BehaviorChecks {
    pub(in crate::windows_app::ui) fn create(
        controls: ControlParent,
        language: Language,
        ids: [i32; 3],
        ys: [i32; 3],
        x: i32,
        width: i32,
        height: i32,
    ) -> Result<Self> {
        let mut checks = Self::default();
        for (i, label) in Self::labels(language.strings()).into_iter().enumerate() {
            let control = controls.checkbox(ids[i], label, [x, ys[i], width, height])?;
            set_rtl_reading(control, language.is_rtl());
            checks.handles[i] = control;
        }
        Ok(checks)
    }
    pub(super) fn localize(&self, language: Language) {
        for (control, label) in self
            .handles
            .into_iter()
            .zip(Self::labels(language.strings()))
        {
            set_rtl_reading(control, language.is_rtl());
            set_text(control, label);
        }
    }
    pub(super) fn live_update(&self, command: Command) -> Option<PreferenceUpdate> {
        if command.source.is_invalid() || command.notification != BN_CLICKED as u16 {
            return None;
        }
        let index = self
            .handles
            .iter()
            .position(|&handle| handle == command.source)?;
        Some(Self::UPDATES[index](is_checked(command.source)))
    }
}

macro_rules! bind_behavior_checks {
    ($($field:ident => $update:ident),+ $(,)?) => {
        impl BehaviorChecks {
            const UPDATES: [fn(bool) -> PreferenceUpdate; 3] = [$(PreferenceUpdate::$update,)+];

            pub(in crate::windows_app::ui) fn labels(strings: &Strings) -> [&str; 3] {
                [$(strings.$field(),)+]
            }

            pub(in crate::windows_app::ui) fn select(&self, values: Preferences) {
                for (control, value) in self.handles.into_iter().zip([$(values.$field,)+]) {
                    set_checkbox(control, value);
                }
            }

            pub(super) fn selected(&self, values: Preferences) -> Preferences {
                let [$($field,)+] = self.handles.map(is_checked);
                Preferences { $($field,)+ ..values }
            }
        }
    };
}

bind_behavior_checks! {
    start_minimized => StartMinimized,
    launch_on_startup => LaunchOnStartup,
    hide_to_tray_on_close => HideToTrayOnClose,
}

#[cfg(test)]
mod tests {
    use super::super::super::win32;
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GetWindowLongPtrW, WS_EX_RTLREADING,
    };

    #[test]
    fn behavior_captions_follow_the_selected_reading_direction() {
        let window = win32::TestWindow::new([0; 4]);
        let checks =
            BehaviorChecks::create(window.controls, Language::Ar, [1, 2, 3], [0; 3], 0, 0, 0)
                .unwrap();
        let reads_rtl =
            |hwnd| unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_RTLREADING.0 != 0 };
        assert!(checks.handles.into_iter().all(reads_rtl));
        for language in [Language::Fr, Language::Ar] {
            checks.localize(language);
            assert!(
                checks
                    .handles
                    .into_iter()
                    .all(|hwnd| reads_rtl(hwnd) == language.is_rtl())
            );
        }
    }
}
