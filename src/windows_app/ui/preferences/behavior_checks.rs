use super::super::prelude::*;
use super::super::win32::{is_checked, set_checkbox, set_rtl_reading, set_text};
use crate::config::{PreferenceUpdate, Preferences};
use crate::i18n::{Language, Strings};

#[derive(Default)]
pub(in super::super) struct BehaviorChecks {
    pub(in super::super) handles: [HWND; 3],
}

impl BehaviorChecks {
    pub(in super::super) fn create(
        controls: ControlParent,
        language: Language,
        ids: [i32; 3],
        [x, y, width, height]: [i32; 4],
        step: i32,
    ) -> Result<Self> {
        let mut checks = Self::default();
        for (i, label) in Self::labels(language.strings()).into_iter().enumerate() {
            let control =
                controls.checkbox(ids[i], label, [x, y + step * i as i32, width, height])?;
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
}

macro_rules! bind_behavior_checks {
    ($($field:ident => $update:ident),+ $(,)?) => {
        impl BehaviorChecks {
            pub(super) fn click(&self, command: Command, values: &mut Preferences) -> Option<PreferenceUpdate> {
                if command.source.is_invalid() || command.notification != BN_CLICKED as u16 {
                    return None;
                }
                let [$($field,)+] = self.handles;
                $(if command.source == $field {
                    values.$field = is_checked($field);
                    return Some(PreferenceUpdate::$update(values.$field));
                })+
                None
            }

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

    #[test]
    fn behavior_captions_follow_the_selected_reading_direction() {
        let window = win32::TestWindow::new([0; 4]);
        let checks =
            BehaviorChecks::create(window.controls, Language::Ar, [1, 2, 3], [0; 4], 0).unwrap();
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
