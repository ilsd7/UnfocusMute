use super::super::{
    config_store::LaunchOrigin,
    status::{IssueState, StatusIssue},
    theme::{resolve_theme, set_active_theme},
};
use crate::config::{AppConfig, AppConfigLoad, ConfigSourceStamp, Preferences};
use crate::windows_app::error::{AppError, Result};
use crate::windows_app::startup::StartupSetting;
use std::io;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LaunchKind {
    Setup,
    Existing,
    Replacement,
}

pub(super) struct LaunchConfig {
    pub(super) config: AppConfig,
    pub(super) origin: LaunchOrigin,
    pub(super) issues: IssueState,
    kind: LaunchKind,
}

impl LaunchConfig {
    pub(super) fn start_hidden(&self, forced: bool) -> bool {
        self.kind == LaunchKind::Existing && (forced || self.config.start_minimized)
    }

    pub(super) fn startup_notice_requested(&self) -> bool {
        self.kind == LaunchKind::Setup
            && matches!(self.origin, LaunchOrigin::Confirmed(_))
            && StartupSetting::from(&self.config) == StartupSetting::Minimized
    }

    pub(super) fn load(
        replacement_pending: bool,
        prompt: impl FnOnce(&AppConfig) -> Result<Option<Preferences>>,
    ) -> Result<Option<Self>> {
        let loaded = if replacement_pending {
            // 이전 버전은 초기 설정을 마친 뒤에도 설정 파일이 없을 수 있음
            match AppConfig::load_existing() {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    Ok(Some(AppConfigLoad::default()))
                }
                result => result.map(|config| Some(AppConfigLoad::existing(config))),
            }
        } else {
            AppConfig::load_at_startup()
        };
        let apply_theme = |config: &AppConfig| set_active_theme(resolve_theme(config.theme));
        let launch = Self::prepare(
            loaded,
            replacement_pending,
            |config| {
                apply_theme(config);
                prompt(config)
            },
            AppConfig::save_first_run,
        )?;
        if let Some(config) = launch
            .as_ref()
            .filter(|launch| launch.kind != LaunchKind::Setup)
        {
            apply_theme(&config.config);
        }
        Ok(launch)
    }

    fn prepare(
        config_result: io::Result<Option<AppConfigLoad>>,
        replacement_pending: bool,
        prompt: impl FnOnce(&AppConfig) -> Result<Option<Preferences>>,
        save_first_run: impl FnOnce(&AppConfig) -> io::Result<ConfigSourceStamp>,
    ) -> Result<Option<Self>> {
        let mut initial_issues = IssueState::default();
        let kind = match &config_result {
            Ok(None) => LaunchKind::Setup,
            _ if replacement_pending => LaunchKind::Replacement,
            _ => LaunchKind::Existing,
        };
        let AppConfigLoad {
            mut config,
            recovered_error,
            source_stamp,
        } = match config_result {
            Ok(load) => load.unwrap_or_default(),
            Err(error) if replacement_pending => {
                return Err(AppError::from(format!(
                    "prepare replacement config: {error}"
                )));
            }
            Err(error) => {
                initial_issues.record_config_error(StatusIssue::config_read_failure(&error));
                AppConfigLoad::default()
            }
        };
        if let Some(error) = recovered_error {
            initial_issues.set_with_detail(StatusIssue::ConfigRecovered, error.to_string());
        }
        let origin = if kind == LaunchKind::Setup {
            let Some(preferences) = prompt(&config)? else {
                return Ok(None);
            };
            preferences.apply_to(&mut config);
            match save_first_run(&config) {
                Ok(stamp) => LaunchOrigin::Confirmed(stamp),
                Err(error) => {
                    initial_issues
                        .set_with_detail(StatusIssue::ConfigSaveFailed, error.to_string());
                    LaunchOrigin::UnsavedSetup
                }
            }
        } else if replacement_pending || initial_issues.config_load_failed() {
            LaunchOrigin::WaitingForReadableFile
        } else {
            LaunchOrigin::Confirmed(source_stamp)
        };
        Ok(Some(Self {
            config,
            origin,
            issues: initial_issues,
            kind,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unexpected_save(_: &AppConfig) -> io::Result<ConfigSourceStamp> {
        panic!("setup should not write settings")
    }

    #[test]
    fn cancelling_setup_stops_launch_and_start_preserves_uncommitted_choices() {
        let base = AppConfig::default();
        assert!(
            LaunchConfig::prepare(Ok(None), false, |_| Ok(None), unexpected_save)
                .unwrap()
                .is_none()
        );

        let chosen = Preferences {
            language: crate::i18n::Language::Ko,
            launch_on_startup: true,
            ..Preferences::from(&base)
        };
        let launch = LaunchConfig::prepare(
            Ok(None),
            false,
            |_| Ok(Some(chosen)),
            |_| Err(io::Error::from(io::ErrorKind::WouldBlock)),
        )
        .unwrap()
        .unwrap();
        assert_eq!(Preferences::from(&launch.config), chosen);
        assert_eq!(launch.origin, LaunchOrigin::UnsavedSetup);
        assert!(!launch.startup_notice_requested());
        assert!(!launch.start_hidden(true));
        assert!(launch.issues.contains(StatusIssue::ConfigSaveFailed));
    }

    #[test]
    fn setup_and_replacement_always_start_visible() {
        for kind in [
            LaunchKind::Setup,
            LaunchKind::Replacement,
            LaunchKind::Existing,
        ] {
            let mut launch = LaunchConfig {
                config: AppConfig::default(),
                origin: LaunchOrigin::Confirmed(ConfigSourceStamp::Unknown),
                issues: IssueState::default(),
                kind,
            };
            for prefer_tray in [false, true] {
                launch.config.start_minimized = prefer_tray;
                for forced in [false, true] {
                    assert_eq!(
                        launch.start_hidden(forced),
                        kind == LaunchKind::Existing && (prefer_tray || forced)
                    );
                }
            }
        }
    }

    #[test]
    fn existing_launch_keeps_the_file_snapshot_and_handoff_rechecks() {
        let base = AppConfig {
            theme: crate::config::ThemePreference::Light,
            ..Default::default()
        };
        let original_stamp =
            ConfigSourceStamp::Present(crate::config::ConfigFileStamp::for_test(b"{}"));
        let existing = AppConfigLoad {
            source_stamp: original_stamp.clone(),
            ..AppConfigLoad::existing(base.clone())
        };
        let launch = LaunchConfig::prepare(
            Ok(Some(existing)),
            false,
            |_| panic!("existing setup"),
            unexpected_save,
        )
        .unwrap()
        .unwrap();
        assert_eq!(launch.origin, LaunchOrigin::Confirmed(original_stamp));

        let handoff = LaunchConfig::prepare(
            Ok(Some(AppConfigLoad::existing(base))),
            true,
            |_| panic!("a replacement must skip initial setup"),
            unexpected_save,
        )
        .unwrap()
        .unwrap();
        assert_eq!(handoff.kind, LaunchKind::Replacement);
        assert_eq!(handoff.origin, LaunchOrigin::WaitingForReadableFile);
    }
}
