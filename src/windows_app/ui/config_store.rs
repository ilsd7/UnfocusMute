use super::constants::CONFIG_RELOAD_CHECK_INTERVAL;
use super::status::{ConfigFailure, StatusIssue};
use crate::config::{
    AppConfig, ConfigFileStamp, ConfigSourceStamp, ConfigStampCache, ConfigWriteMode, Preferences,
    TargetMove, TargetProcess, WindowPosition, WindowSize, cached_config_file_path,
    merge_pending_config_changes, read_config_snapshot,
};
use crate::windows_app::startup::StartupSetting;
use std::io;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

pub(super) enum Reload {
    IfChanged,
    Periodic,
    Handoff,
}

pub(super) enum ConfigReload {
    Unchanged,
    // 읽는 동안 파일이 바뀌면 저장 직전에는 다시 읽고, 일반 조회는 다음 차례로 미룸
    Retry,
    Read(Option<AppConfig>),
    Failed(Rc<io::Error>),
}

pub(super) enum ConfigSave {
    Saved(Option<Rc<io::Error>>),
    Retry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ConfigSaveIntent {
    InitialPreferences,
    Settings,
    RuntimeMuteState,
}

#[derive(Debug, PartialEq)]
pub(super) enum LaunchOrigin {
    Confirmed(ConfigSourceStamp),
    WaitingForReadableFile,
    UnsavedSetup,
}

struct PlacementField<T> {
    observed: Option<T>,
    edited: bool,
}

impl<T: Copy + Eq> PlacementField<T> {
    fn new() -> Self {
        Self {
            observed: None,
            edited: false,
        }
    }

    fn observe(&mut self, local: &mut Option<T>, actual: T) {
        let previous = self.observed.replace(actual);
        if previous != Some(actual) {
            self.edited |= previous.is_some();
            *local = Some(actual);
        }
    }

    fn merged(&self, base: Option<T>, local: Option<T>, disk: Option<T>) -> Option<T> {
        // 창을 직접 옮기거나 크기를 바꾼 적이 없으면 설정 파일에서 편집한 값 우선
        if local != base && (self.edited || disk == base) {
            local
        } else {
            disk
        }
    }
}

fn configs_match_ignoring_runtime_mute(left: &AppConfig, right: &AppConfig) -> bool {
    if !left.same_settings(right) || left.targets.len() != right.targets.len() {
        return false;
    }
    Rc::ptr_eq(&left.targets, &right.targets)
        || left
            .targets
            .iter()
            .zip(right.targets.iter())
            .all(|(saved, current)| saved.same_registration(current))
}

pub(super) struct ConfigStore {
    persisted: AppConfig,
    pub(super) awaiting_initial_load: bool,
    pub(super) pending: Option<ConfigSaveIntent>,
    // 편집 중인 설정과 별개로 파일에서 확인한 값만 시작 프로그램에 반영
    pub(super) committed_startup: Option<StartupSetting>,
    pub(super) startup_attempts_left: Option<(StartupSetting, u8)>,
    stamp: ConfigSourceStamp,
    file_watch: ConfigStampCache,
    next_check: Instant,
    rejected: Option<Rc<io::Error>>,
    position: PlacementField<WindowPosition>,
    size: PlacementField<WindowSize>,
}

impl ConfigStore {
    pub(super) fn persisted(&self) -> &AppConfig {
        &self.persisted
    }

    pub(super) fn new(config: &AppConfig, origin: LaunchOrigin) -> Self {
        let confirmed = matches!(origin, LaunchOrigin::Confirmed(_));
        let unsaved_setup = origin == LaunchOrigin::UnsavedSetup;
        Self {
            // 첫 실행 중 복원된 파일에는 음소거 기록이 있을 수 있어 기본값을 병합 기준으로 사용
            persisted: if unsaved_setup {
                AppConfig::default()
            } else {
                config.clone()
            },
            awaiting_initial_load: !confirmed,
            pending: unsaved_setup.then_some(ConfigSaveIntent::InitialPreferences),
            committed_startup: confirmed.then(|| config.into()),
            startup_attempts_left: None,
            stamp: match origin {
                LaunchOrigin::Confirmed(stamp @ ConfigSourceStamp::Present(_)) => stamp,
                _ => ConfigSourceStamp::Unknown,
            },
            file_watch: ConfigStampCache::default(),
            next_check: Instant::now() + CONFIG_RELOAD_CHECK_INTERVAL,
            rejected: None,
            position: PlacementField::new(),
            size: PlacementField::new(),
        }
    }

    pub(super) fn observe_window_placement(
        &mut self,
        local: &mut AppConfig,
        position: WindowPosition,
        size: WindowSize,
    ) {
        self.position.observe(&mut local.window_position, position);
        self.size.observe(&mut local.window_size, size);
    }

    pub(super) fn window_placement_dirty(&self, local: &AppConfig) -> bool {
        local.window_position != self.persisted.window_position
            || local.window_size != self.persisted.window_size
    }

    pub(super) fn reload(&mut self, when: Reload) -> ConfigReload {
        if matches!(when, Reload::Periodic) {
            let now = Instant::now();
            if now < self.next_check {
                return ConfigReload::Unchanged;
            }
            self.next_check = now + CONFIG_RELOAD_CHECK_INTERVAL;
        }
        let force = matches!(when, Reload::Handoff);
        let path = match cached_config_file_path() {
            Ok(path) => path,
            Err(_) if !force && !self.reload_needed(None) => return ConfigReload::Unchanged,
            Err(error) => return ConfigReload::Failed(error.into()),
        };
        self.read_if_changed(path, force)
            .unwrap_or_else(|e| ConfigReload::Failed(e.into()))
    }

    pub(super) fn read_if_changed(&mut self, path: &Path, force: bool) -> io::Result<ConfigReload> {
        if !force {
            let current = self.file_watch.current(path).into();
            if self.stamp == current {
                // 저장 직후의 첫 알림을 확인하면 감시기와 같은 버퍼를 공유
                self.stamp = current;
                return Ok(ConfigReload::Unchanged);
            }
        }
        let snapshot = read_config_snapshot(path).inspect_err(|_| self.forget_source())?;
        let current = self.file_watch.current(path);
        if current != snapshot {
            self.forget_source();
            self.file_watch = ConfigStampCache::default();
            return Ok(ConfigReload::Retry);
        }
        Ok(self.decode_snapshot(current))
    }

    fn forget_source(&mut self) {
        self.stamp = ConfigSourceStamp::Unknown;
        self.committed_startup = None;
        self.rejected = None;
    }

    fn decode_snapshot(&mut self, snapshot: Option<ConfigFileStamp>) -> ConfigReload {
        self.committed_startup = None;
        let previous = std::mem::replace(&mut self.stamp, snapshot.into());
        let rejected = self.rejected.take();
        let ConfigSourceStamp::Present(current) = &self.stamp else {
            return ConfigReload::Read(self.awaiting_initial_load.then(AppConfig::default));
        };
        let error = match (previous, rejected) {
            (ConfigSourceStamp::Present(old), Some(error)) if old.bytes() == current.bytes() => {
                error
            }
            _ => match current.decode() {
                Ok(config) => {
                    self.committed_startup = Some(StartupSetting::from(&config));
                    return ConfigReload::Read(Some(config));
                }
                Err(error) => Rc::new(error),
            },
        };
        self.rejected = Some(error.clone());
        ConfigReload::Failed(error)
    }

    fn save_mode(
        &self,
        config: &AppConfig,
        intent: ConfigSaveIntent,
    ) -> Result<ConfigWriteMode, ConfigFailure> {
        if let Some(error) = &self.rejected {
            if self.can_repair_rejected_file() {
                return Ok(ConfigWriteMode::Repair);
            }
            return Err(StatusIssue::config_read_failure(error));
        }
        if intent == ConfigSaveIntent::RuntimeMuteState
            && matches!(self.stamp, ConfigSourceStamp::Present(_))
            && configs_match_ignoring_runtime_mute(&self.persisted, config)
        {
            Ok(ConfigWriteMode::MuteMarkersOnly)
        } else {
            Ok(ConfigWriteMode::Full)
        }
    }

    // 이전 버전이 종료 직전에 저장한 음소거 기록을 놓치지 않도록 넘겨받은 항목만 삭제 보류
    pub(super) fn awaiting_mute_records(&self, targets: &[TargetProcess]) -> bool {
        self.awaiting_initial_load
            && targets
                .iter()
                .any(|t| self.persisted.contains_normalized_target(t.identity()))
    }

    pub(super) fn can_repair_rejected_file(&self) -> bool {
        matches!(self.stamp, ConfigSourceStamp::Present(_))
            && self
                .rejected
                .as_ref()
                .is_some_and(|e| e.kind() == io::ErrorKind::InvalidData)
    }

    pub(super) fn accept_loaded(
        &mut self,
        local: &AppConfig,
        disk: &mut AppConfig,
        movement: Option<&TargetMove>,
    ) {
        // 로컬 편집은 직전 저장본과 비교하고, 새로 읽은 파일은 다음 병합의 기준으로 보관
        let base = std::mem::replace(&mut self.persisted, disk.clone());
        let position = self.position.merged(
            base.window_position,
            local.window_position,
            disk.window_position,
        );
        let size = self
            .size
            .merged(base.window_size, local.window_size, disk.window_size);
        if let Some(intent) = self.pending {
            merge_pending_config_changes(&base, local, disk, movement);
            if intent == ConfigSaveIntent::InitialPreferences {
                // 초기 설정을 마치면 그대로 둔 기본값도 사용자가 선택한 값으로 병합
                Preferences::from(local).apply_to(disk);
            }
        }
        (disk.window_position, disk.window_size) = (position, size);
    }

    pub(super) fn merge_loaded_for_save(
        &mut self,
        local: &AppConfig,
        mut disk: AppConfig,
        movement: Option<&TargetMove>,
    ) -> Option<AppConfig> {
        if !self.awaiting_initial_load && disk == self.persisted {
            return None;
        }
        self.accept_loaded(local, &mut disk, movement);
        // 처음 읽은 설정이 메모리의 값과 같아도 음소거 기록과 자동 실행 경로는 확인해야 함
        (self.awaiting_initial_load || disk != *local).then_some(disk)
    }

    pub(super) fn save(
        &mut self,
        path: &Path,
        config: &AppConfig,
        intent: ConfigSaveIntent,
    ) -> Result<ConfigSave, ConfigFailure> {
        let expected_stamp = self.file_watch.current(path);
        if self.reload_needed(expected_stamp.clone()) {
            return Ok(ConfigSave::Retry);
        }
        let mode = self.save_mode(config, intent)?;
        let failure = if mode == ConfigWriteMode::Repair {
            StatusIssue::ConfigInvalid
        } else {
            StatusIssue::ConfigSaveFailed
        };
        let Some(written_stamp) = config
            .save_to_path_guarded(path, expected_stamp, mode)
            .map_err(|error| (failure, error.to_string()))?
        else {
            // 확인한 파일과 실제 교체 대상이 달라졌으므로 다음 시도에서 다시 조회
            self.file_watch = ConfigStampCache::default();
            return Ok(ConfigSave::Retry);
        };
        Ok(self.record_saved(config, written_stamp))
    }

    fn record_saved(&mut self, config: &AppConfig, written_stamp: ConfigSourceStamp) -> ConfigSave {
        self.stamp = written_stamp;
        self.committed_startup = Some(config.into());
        self.persisted.clone_from(config);
        self.pending = None;
        self.next_check = Instant::now() + CONFIG_RELOAD_CHECK_INTERVAL;
        ConfigSave::Saved(self.rejected.take())
    }

    fn reload_needed(&self, current: Option<ConfigFileStamp>) -> bool {
        self.stamp != current.into()
    }
}

#[cfg(test)]
mod tests;
