use super::{AppConfig, ThemePreference, replace_changed};
use crate::i18n::Language;

macro_rules! define_preferences {
    ($($variant:ident => $field:ident: $value:ty),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(crate) struct Preferences {
            $(pub(crate) $field: $value,)+
        }

        impl From<&AppConfig> for Preferences {
            fn from(config: &AppConfig) -> Self {
                Self { $($field: config.$field,)+ }
            }
        }

        impl Preferences {
            pub(crate) fn apply_to(self, config: &mut AppConfig) {
                $(config.$field = self.$field;)+
            }
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(crate) enum PreferenceUpdate {
            $($variant($value),)+
        }

        impl PreferenceUpdate {
            pub(crate) fn apply_to(self, config: &mut AppConfig) -> bool {
                match self {
                    $(Self::$variant(value) => replace_changed(&mut config.$field, value),)+
                }
            }
        }
    };
}

define_preferences! {
    Language => language: Language,
    Theme => theme: ThemePreference,
    StartMinimized => start_minimized: bool,
    LaunchOnStartup => launch_on_startup: bool,
    HideToTrayOnClose => hide_to_tray_on_close: bool,
}
