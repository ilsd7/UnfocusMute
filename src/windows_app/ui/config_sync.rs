use super::config_store::{ConfigReload, ConfigSave, ConfigSaveIntent, ConfigStore};
use super::state::{ConfigFailure, IssueState, StatusIssue};
use super::theme::resolve_theme;
use super::timers::TimerUpdate;
use super::{AppWindow, Reload};
use crate::config::{AppConfig, TargetMove, cached_config_file_path};
use crate::windows_app::audio::MuteRecovery;
use crate::windows_app::startup::{StartupSetting, set_launch_on_startup};
use std::{borrow::Cow, path::Path};

#[derive(Clone, Copy)]
enum Change<'a> {
    Save(ConfigSaveIntent),
    Edit(&'a dyn Fn(&mut AppConfig) -> bool),
    Move(&'a TargetMove),
}

impl Change<'_> {
    fn candidate(self, current: &AppConfig) -> Option<Cow<'_, AppConfig>> {
        let Self::Edit(edit) = self else {
            return Some(Cow::Borrowed(current));
        };
        let mut next = current.clone();
        edit(&mut next).then_some(Cow::Owned(next))
    }
}

pub(super) fn sync_startup_setting(
    store: &mut ConfigStore,
    issues: &mut IssueState,
    retry_setting: Option<StartupSetting>,
    apply: impl FnOnce(StartupSetting) -> crate::windows_app::error::Result<()>,
) -> bool {
    let Some(setting) = store.committed_startup else {
        return false;
    };
    let attempts_left = match store.startup_attempts_left {
        Some((previous, left)) if previous == setting => {
            if left == 0 || retry_setting != Some(setting) {
                return false;
            }
            left
        }
        _ => 3,
    };
    let issue = StatusIssue::StartupUpdateFailed;
    let (remaining, changed) = match apply(setting) {
        Ok(()) => (0, issues.clear(issue)),
        Err(error) => (attempts_left - 1, issues.set_with_detail(issue, error)),
    };
    store.startup_attempts_left = Some((setting, remaining));
    changed
}

impl AppWindow {
    pub(super) fn sync_committed_startup(&mut self, retry_setting: Option<StartupSetting>) -> bool {
        !self.runtime.waiting_for_handoff()
            && sync_startup_setting(
                &mut self.config_store,
                &mut self.issues,
                retry_setting,
                set_launch_on_startup,
            )
    }

    pub(super) fn reload_config(&mut self, when: Reload) -> bool {
        match self.config_store.reload(when) {
            ConfigReload::Unchanged | ConfigReload::Retry => false,
            ConfigReload::Read(config) => {
                self.clear_issues(StatusIssue::CONFIG_READ_ERRORS);
                let Some(mut config) = config else {
                    return false;
                };
                self.config_store
                    .accept_loaded(&self.config, &mut config, None);
                self.sync_committed_startup(None);
                self.apply_external_config(config)
            }
            ConfigReload::Failed(error) => {
                self.record_config_error(StatusIssue::config_read_failure(&error));
                false
            }
        }
    }

    fn confirm_initial_config(&mut self) -> bool {
        if !std::mem::take(&mut self.config_store.awaiting_initial_load) {
            return false;
        }
        self.runtime.recovery = MuteRecovery::new(&self.config);
        self.runtime
            .recovery
            .measure(&self.runtime.live, &self.config.targets);
        self.runtime.retry_foreground = !self.runtime.recovery.is_empty();
        true
    }

    fn apply_external_config(&mut self, config: AppConfig) -> bool {
        let before = std::mem::replace(&mut self.config, config);
        let had_pending_recovery = !self.runtime.recovery.is_empty();
        let initial = self.confirm_initial_config();
        if self.runtime.live.ending() {
            return false;
        }
        if !initial {
            self.restore_stopped_targets(&before.targets);
            if self
                .runtime
                .recovery
                .reload(&mut self.config, &self.runtime.live)
            {
                self.config_store
                    .pending
                    .get_or_insert(ConfigSaveIntent::RuntimeMuteState);
            }
        }
        let targets_changed = before.targets != self.config.targets;
        let matcher_changed = targets_changed
            && self
                .runtime
                .rules
                .update(&before.targets, &self.config.targets);
        let has_pending_recovery = !self.runtime.recovery.is_empty();
        // 설정에서 항목이나 복구 기록을 지워도 이미 확보한 세션은 복원하거나 다시 기록해야 함
        let audio_work_changed = matcher_changed
            || (initial && self.monitors_targets())
            || had_pending_recovery != has_pending_recovery
            || (targets_changed
                && self
                    .runtime
                    .live
                    .any(|name, pid| !self.runtime.rules.matches(&self.config.targets, name, pid)));
        if before.theme != self.config.theme {
            self.apply_resolved_theme(resolve_theme(self.config.theme));
        }
        let language_changed = before.language != self.config.language;
        if targets_changed && !language_changed {
            self.rebuild_target_list();
        }
        if audio_work_changed {
            self.release_idle_audio();
        }
        if self.runtime.active() {
            if before.polling_interval_ms != self.config.polling_interval_ms {
                self.update_timers(TimerUpdate::RestartAudio);
                self.last_status = None;
            } else if audio_work_changed {
                self.update_timers(TimerUpdate::SyncAudio);
            }
        }
        if language_changed {
            self.refresh_text();
        } else {
            self.update_status();
        }
        audio_work_changed
    }

    pub(super) fn save_config(&mut self) -> bool {
        self.save(Change::Save(ConfigSaveIntent::Settings))
    }

    pub(super) fn save_reorder(&mut self, movement: &TargetMove) -> bool {
        self.save(Change::Move(movement))
    }

    // 메모리에 반영한 편집은 성공으로 처리하고, 파일 쓰기만 실패하면 다음에 다시 저장
    pub(super) fn save_config_edit(&mut self, edit: impl Fn(&mut AppConfig) -> bool) -> bool {
        self.save(Change::Edit(&edit))
    }

    pub(super) fn save_runtime_mute_state(&mut self) {
        self.save(Change::Save(if self.runtime.live.ending() {
            ConfigSaveIntent::Settings
        } else {
            ConfigSaveIntent::RuntimeMuteState
        }));
    }

    pub(super) fn retry_pending_config_save(&mut self) -> bool {
        self.config_store
            .pending
            .is_none_or(|intent| self.save(Change::Save(intent)))
    }

    fn save(&mut self, change: Change<'_>) -> bool {
        let intent = match (self.config_store.pending, change) {
            (Some(pending), _) if pending != ConfigSaveIntent::RuntimeMuteState => pending,
            (_, Change::Save(intent)) => intent,
            _ => ConfigSaveIntent::Settings,
        };
        // 편집 후보는 아직 메모리에 반영되지 않았으므로 외부 파일을 읽을 때 병합할 대상에서 제외
        if !matches!(change, Change::Edit(_)) {
            self.config_store.pending = Some(intent);
        }
        let saved = cached_config_file_path()
            .map_err(|error| StatusIssue::config_read_failure(&error))
            .and_then(|path| self.persist_config(path, intent, change));
        let accepted = saved.unwrap_or_else(|failure| {
            // 파일을 잠시 쓸 수 없을 때만 편집을 보관하고 용량 초과는 재시도하지 않음
            let draft = change.candidate(&self.config);
            let mut retained = false;
            if let Some(Cow::Owned(next)) = draft
                && next.fits_settings_file()
            {
                self.config = next;
                self.config_store.pending = Some(intent);
                retained = true;
            }
            self.record_config_error(failure);
            retained
        });
        if self.sync_committed_startup(None) {
            self.update_status();
        }
        accepted
    }

    fn persist_config(
        &mut self,
        path: &Path,
        intent: ConfigSaveIntent,
        change: Change<'_>,
    ) -> Result<bool, ConfigFailure> {
        let movement = match change {
            Change::Move(movement) => Some(movement),
            _ => None,
        };
        const SAVE_RETRY_LIMIT: usize = 3;
        for _ in 0..SAVE_RETRY_LIMIT {
            let store = &mut self.config_store;
            match store
                .read_if_changed(path, store.awaiting_initial_load)
                .map_err(|error| StatusIssue::config_read_failure(&error))?
            {
                ConfigReload::Retry => continue,
                ConfigReload::Read(Some(disk)) => {
                    if let Some(config) = store.merge_loaded_for_save(&self.config, disk, movement)
                    {
                        self.apply_external_config(config);
                    }
                }
                _ => {}
            }

            let Some(candidate) = change.candidate(&self.config) else {
                return Ok(false);
            };
            let ConfigSave::Saved(recovered_error) =
                self.config_store.save(path, &candidate, intent)?
            else {
                continue;
            };
            if let Cow::Owned(config) = candidate {
                self.config = config;
            }
            if self.confirm_initial_config() && self.runtime.is_running() {
                self.update_timers(TimerUpdate::SyncAudio);
            }
            if let Some(error) = recovered_error {
                self.report_issue(StatusIssue::ConfigRestored, Some(error.to_string()));
            }
            self.clear_issues(StatusIssue::CONFIG_ERRORS);
            return Ok(true);
        }
        Err((
            StatusIssue::ConfigSaveFailed,
            "config file kept changing while the app was saving".into(),
        ))
    }

    fn record_config_error(&mut self, failure: ConfigFailure) {
        let changed = self.issues.record_config_error(failure);
        self.refresh_changed_issue(changed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::TestDir;
    use std::{cell::Cell, fs};
    use windows::Win32::UI::WindowsAndMessaging::HWND_MESSAGE;

    fn save_during_external_edit(
        replacement: &[u8],
    ) -> (TestDir, Result<bool, ConfigFailure>, IssueState) {
        let dir = TestDir::containing(b"{}");
        let mut app = AppWindow::for_test(AppConfig::default(), Some(HWND_MESSAGE));
        app.runtime.live.end_session();
        app.issues.set(StatusIssue::ConfigRecovered);
        app.issues.set(StatusIssue::ConfigSaveFailed);
        let attempts = Cell::new(0);
        let result = app.persist_config(
            &dir.config(),
            ConfigSaveIntent::Settings,
            Change::Edit(&|config| {
                if attempts.replace(attempts.get() + 1) == 0 {
                    dir.write_config(replacement);
                }
                config.start_minimized = false;
                true
            }),
        );
        assert_eq!(attempts.get(), 2);
        (dir, result, app.issues)
    }

    #[test]
    fn saving_reapplies_the_local_edit_to_the_new_external_settings() {
        let (dir, result, issues) =
            save_during_external_edit(br#"{"hide_to_tray_on_close":false}"#);
        assert!(matches!(result, Ok(true)));
        assert_eq!(issues.visible(), Some(StatusIssue::ConfigRecovered));
        assert!(!issues.contains(StatusIssue::ConfigRestored));
        let saved = AppConfig::from_file_bytes(&dir.read_config()).unwrap();
        assert!(!saved.start_minimized && !saved.hide_to_tray_on_close);
    }

    #[test]
    fn saving_backs_up_a_malformed_replacement_and_preserves_an_unsupported_one() {
        let broken = b"{broken";
        let (dir, result, issues) = save_during_external_edit(broken);
        assert!(matches!(result, Ok(true)));
        assert!(issues.contains(StatusIssue::ConfigRestored));
        let saved = AppConfig::from_file_bytes(&dir.read_config()).unwrap();
        assert!(!saved.start_minimized);
        let backups = dir.invalid_backups();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read(&backups[0]).unwrap(), broken);

        let future = format!(r#"{{"version":{}}}"#, AppConfig::default().version + 1);
        let (dir, result, _) = save_during_external_edit(future.as_bytes());
        assert!(matches!(result, Err((StatusIssue::ConfigUnsupported, _))));
        assert_eq!(dir.read_config(), future.as_bytes());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn handoff_keeps_registration_metadata_for_repair_without_monitoring_the_preview() {
        let mut config = AppConfig::default();
        config.add_target("game.exe");
        config.add_pid_target("helper.exe", 42);
        config.set_target_note_at(0, "note");
        config.move_target_row(1, 0).unwrap();
        config.targets_mut()[0].managed_muted = true;
        let mut app = AppWindow::for_test(config.clone(), Some(HWND_MESSAGE));

        config.targets_mut()[0].managed_muted = false;
        assert_eq!(app.config, config);
        assert_eq!(app.config_store.persisted(), &config);
        assert!(app.runtime.recovery.is_empty());
        assert!(!app.monitors_targets());
        app.runtime.deactivate();
        assert!(app.runtime.waiting_for_handoff());
        assert!(!app.runtime.active());
    }
}
