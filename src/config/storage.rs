mod codec;
mod decode;
mod replace_file;
mod staged_file;

use codec::{checked_file_len, serialize_config};
use replace_file::commit_file;
use staged_file::{backup_invalid_config_bytes, write_pending_config};

use super::{AppConfig, stamp::*};

use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Default)]
pub struct AppConfigLoad {
    pub config: AppConfig,
    pub recovered_error: Option<io::Error>,
    pub(crate) source_stamp: ConfigSourceStamp,
}

#[cfg(windows)]
impl AppConfigLoad {
    pub(crate) fn existing(config: AppConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum ConfigSourceStamp {
    #[default]
    Unknown,
    Missing,
    Present(ConfigFileStamp),
}

impl From<Option<ConfigFileStamp>> for ConfigSourceStamp {
    fn from(stamp: Option<ConfigFileStamp>) -> Self {
        stamp.map_or(Self::Missing, Self::Present)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ConfigWriteMode {
    Full,
    // 파싱에 실패한 파일은 교체 직전에 대조한 원본을 별도 보관
    Repair,
    // 음소거 기록만 바뀌어도 파일 전체를 교체하되, 설정 정규화와 강제 디스크 동기화는 생략
    MuteMarkersOnly,
}

fn save_error(step: &'static str) -> impl FnOnce(io::Error) -> io::Error {
    move |error| io::Error::new(error.kind(), format!("{step}: {error}"))
}

impl AppConfig {
    pub fn load_at_startup() -> io::Result<Option<AppConfigLoad>> {
        load_at_startup_from_path(cached_config_file_path()?)
    }

    pub fn load_existing() -> io::Result<Self> {
        load_existing_from_path(cached_config_file_path()?)
    }

    pub(crate) fn save_first_run(&self) -> io::Result<ConfigSourceStamp> {
        self.save_to_path_guarded(cached_config_file_path()?, None, ConfigWriteMode::Full)?
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "config file changed before startup settings could be saved",
                )
            })
    }

    /// 그사이 파일이 바뀌면 None, 저장에 성공하면 다음 변경 확인에 사용할 정보를 반환
    pub(crate) fn save_to_path_guarded(
        &self,
        path: &Path,
        expected: Option<ConfigFileStamp>,
        mode: ConfigWriteMode,
    ) -> io::Result<Option<ConfigSourceStamp>> {
        if let Some(parent) = path.parent()
            && !parent.is_dir()
        {
            fs::create_dir_all(parent).map_err(save_error("create settings folder"))?;
        }

        let serialized = serialize_config(self, mode)?;
        let temp = write_pending_config(path, &serialized.bytes, mode)
            .map_err(save_error("write temporary settings"))?;
        if !snapshot_matches(path, expected.as_ref())
            .map_err(save_error("recheck settings before saving"))?
        {
            return Ok(None);
        }
        let backup = if mode == ConfigWriteMode::Repair {
            let original = expected
                .as_ref()
                .and_then(ConfigFileStamp::bytes)
                .ok_or(io::ErrorKind::InvalidData)?;
            Some(
                backup_invalid_config_bytes(path, original)
                    .map_err(save_error("back up invalid settings"))?,
            )
        } else {
            None
        };
        // 쓰기 핸들이 닫힌 임시 파일의 시간과 직접 쓴 바이트만 저장본의 기준으로 사용
        let modified = if serialized.can_reuse_snapshot {
            fs::metadata(temp.path())
                .and_then(|metadata| metadata.modified())
                .ok()
        } else {
            None
        };
        if !commit_file(temp.path(), path, expected, &serialized.bytes, mode)
            .map_err(save_error("replace settings"))?
        {
            return Ok(None);
        }
        for artifact in backup.into_iter().chain([temp]) {
            artifact.keep();
        }
        let written_stamp = modified.map_or(ConfigSourceStamp::Unknown, |time| {
            ConfigSourceStamp::Present(ConfigFileStamp::from_bytes(time, serialized.bytes))
        });
        Ok(Some(written_stamp))
    }
}

pub(crate) fn read_config_snapshot(path: &Path) -> io::Result<Option<ConfigFileStamp>> {
    let Some(file) = open_if_present(path)? else {
        return Ok(None);
    };
    let (metadata, bytes) = read_config_file(file)?;
    Ok(Some(ConfigFileStamp::from_bytes(
        metadata.modified()?,
        bytes,
    )))
}

fn load_at_startup_from_path(path: &Path) -> io::Result<Option<AppConfigLoad>> {
    for _ in 0..3 {
        let stamp = read_config_snapshot(path)?;
        let load = stamp.as_ref().map(ConfigFileStamp::decode).transpose();
        if !snapshot_matches(path, stamp.as_ref())? {
            continue;
        }
        let (config, recovered_error, source_stamp) = match load {
            Ok(None) => return Ok(None),
            Ok(Some(config)) => (config, None, stamp.into()),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                let config = AppConfig::default();
                let Some(written) =
                    config.save_to_path_guarded(path, stamp, ConfigWriteMode::Repair)?
                else {
                    continue;
                };
                (config, Some(error), written)
            }
            Err(error) => return Err(error),
        };
        return Ok(Some(AppConfigLoad {
            config,
            recovered_error,
            source_stamp,
        }));
    }
    Err(io::Error::new(
        io::ErrorKind::WouldBlock,
        "config file kept changing while loading",
    ))
}

fn load_existing_from_path(path: &Path) -> io::Result<AppConfig> {
    let (_, bytes) = read_config_file(fs::File::open(path)?)?;
    AppConfig::from_file_bytes(&bytes)
}

fn read_config_file(file: fs::File) -> io::Result<(fs::Metadata, Vec<u8>)> {
    let metadata = file.metadata()?;
    checked_file_len(metadata.len())?;
    let bytes = read_bounded(file, metadata.len(), false)?;
    checked_file_len(bytes.len() as u64)?;
    Ok((metadata, bytes))
}

fn config_dir_from_env(
    is_windows: bool,
    mut read: impl FnMut(&'static str) -> Option<OsString>,
) -> io::Result<PathBuf> {
    let mut directory = |key| read(key).filter(|path| !path.is_empty()).map(PathBuf::from);
    if is_windows && let Some(appdata) = directory("APPDATA") {
        return Ok(appdata.join("UnfocusMute"));
    }
    if let Some(xdg) = directory("XDG_CONFIG_HOME") {
        return Ok(xdg.join("unfocusmute"));
    }
    let home = directory("HOME")
        .or_else(|| directory("USERPROFILE"))
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "home directory not found"))?;
    Ok(home.join(".config").join("unfocusmute"))
}

pub(crate) fn cached_config_file_path() -> io::Result<&'static Path> {
    static CONFIG_FILE_PATH: OnceLock<PathBuf> = OnceLock::new();

    if let Some(path) = CONFIG_FILE_PATH.get() {
        return Ok(path);
    }
    let mut path = config_dir_from_env(cfg!(windows), env::var_os)?;
    path.push("config.json");
    Ok(CONFIG_FILE_PATH.get_or_init(|| path).as_path())
}

#[cfg(test)]
mod tests;
