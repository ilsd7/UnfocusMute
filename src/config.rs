#![cfg_attr(not(windows), allow(dead_code))]

use crate::i18n::Language;
use serde::{Deserialize, Serialize};
use std::rc::Rc;

mod merge;
mod names;
#[cfg(windows)]
mod preferences;
mod stamp;
mod storage;
mod targets;

pub(crate) use names::*;
#[cfg(windows)]
pub(crate) use targets::{TargetId, TargetMove, push_pid_suffix, stopped_targets};
pub(crate) use targets::{TargetLookup, TargetProcess};
#[cfg(windows)]
pub(crate) use {
    merge::merge_pending_config_changes,
    preferences::{PreferenceUpdate, Preferences},
    stamp::{ConfigFileStamp, ConfigStampCache},
    storage::{
        AppConfigLoad, ConfigSourceStamp, ConfigWriteMode, cached_config_file_path,
        read_config_snapshot,
    },
};

// 현재 설정 형식과 이전 정식 배포본에서 쓰던 형식만 지원
macro_rules! config_versions {
    ($($old:literal),+ => $current:literal) => {
        const CONFIG_VERSION: u32 = $current;
        const SUPPORTED_VERSIONS: &[u64] = &[$($old,)* $current];
        const VERSION_LIST: &str =
            concat!("[", $(stringify!($old), ", ",)* stringify!($current), "]");
    };
}

config_versions!(3, 4, 7 => 10);

const DEFAULT_POLLING_INTERVAL_MS: u64 = 3_000;
const MIN_POLLING_INTERVAL_MS: u64 = 100;
const MAX_POLLING_INTERVAL_MS: u64 = 10_000;
const MAX_CONFIG_FILE_BYTES: u64 = 128 * 1024;
pub(crate) const MAX_TARGET_NOTE_CHARS: usize = 120;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WindowPosition {
    pub x: i32,
    pub y: i32,
}

impl WindowPosition {
    pub(crate) fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WindowSize {
    pub width: i32,
    pub height: i32,
}

impl WindowSize {
    pub(crate) fn new(width: i32, height: i32) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

// 새 설정을 저장 전 비교에서 빠뜨리지 않도록 필드 선언과 비교식을 한곳에 둠
macro_rules! config_fields {
    ($($field:ident: $ty:ty = $default:expr),+ $(,)?) => {
        #[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
        #[serde(default)]
        pub struct Settings<T> {
            $(pub $field: $ty,)+
            #[serde(skip_serializing_if = "targets::is_false")]
            pub(crate) custom_target_order: bool,
            pub targets: T,
        }

        impl<T: Default> Default for Settings<T> {
            fn default() -> Self {
                Self { $($field: $default,)+ custom_target_order: false, targets: T::default() }
            }
        }

        // 마지막 저장본과 등록 목록을 공유하다가 항목이 바뀔 때만 복사
        pub type AppConfig = Settings<Rc<Vec<TargetProcess>>>;

        impl AppConfig {
            fn on_disk<'a>(&'a self, order: &'a [usize]) -> Settings<FileTargets<'a>> {
                Settings {
                    $($field: self.$field,)+
                    custom_target_order: self.custom_target_order,
                    targets: FileTargets { rows: &self.targets, order },
                }
            }

            #[cfg(windows)]
            pub(crate) fn same_settings(&self, other: &Self) -> bool {
                $(self.$field == other.$field &&)+ self.custom_target_order == other.custom_target_order
            }
        }
    };
}

struct FileTargets<'a> {
    rows: &'a [TargetProcess],
    order: &'a [usize],
}

impl Serialize for FileTargets<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.order.is_empty() {
            return self.rows.serialize(serializer);
        }
        serializer.collect_seq(self.order.iter().map(|&i| &self.rows[i]))
    }
}

config_fields! {
    version: u32 = CONFIG_VERSION,
    language: Language = Language::default(),
    theme: ThemePreference = ThemePreference::System,
    window_position: Option<WindowPosition> = None,
    window_size: Option<WindowSize> = None,
    polling_interval_ms: u64 = DEFAULT_POLLING_INTERVAL_MS,
    launch_on_startup: bool = false,
    start_minimized: bool = true,
    hide_to_tray_on_close: bool = true,
}

fn replace_changed<T: PartialEq>(field: &mut T, value: T) -> bool {
    if *field == value {
        return false;
    }
    *field = value;
    true
}

impl AppConfig {
    pub(crate) fn targets_mut(&mut self) -> &mut Vec<TargetProcess> {
        Rc::make_mut(&mut self.targets)
    }

    fn sanitize(&mut self) {
        self.polling_interval_ms = self
            .polling_interval_ms
            .clamp(MIN_POLLING_INTERVAL_MS, MAX_POLLING_INTERVAL_MS);
        if self
            .window_size
            .is_some_and(|size| size.width <= 0 || size.height <= 0)
        {
            self.window_size = None;
        }
        // PID만 다른 등록끼리 파일명을 공유하도록 내용이 같아도 Rc가 다르면 다시 정리
        let ordered = self.targets.is_sorted_by(|a, b| {
            if Rc::ptr_eq(&a.name, &b.name) {
                a.pid < b.pid
            } else {
                a.name < b.name
            }
        });
        if !ordered || !self.targets.iter().all(TargetProcess::is_sanitized) {
            self.deduplicate_targets();
        }
        self.version = CONFIG_VERSION;
    }

    #[cfg(test)]
    pub(crate) fn has_mute_recovery(&self) -> bool {
        self.targets.iter().any(|t| t.managed_muted)
    }

    pub(crate) fn clear_mute_recovery(&mut self) -> bool {
        self.set_mute_markers(|_| false)
    }

    pub(crate) fn set_mute_markers(&mut self, mut muted: impl FnMut(usize) -> bool) -> bool {
        let mut changed = false;
        for i in 0..self.targets.len() {
            let next = muted(i);
            if self.targets[i].managed_muted != next {
                self.targets_mut()[i].managed_muted = next;
                changed = true;
            }
        }
        changed
    }
}

#[cfg(test)]
mod tests;
