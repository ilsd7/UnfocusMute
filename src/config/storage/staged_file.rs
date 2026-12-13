use super::ConfigWriteMode;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fs, io};

pub(super) struct PendingFile(Option<PathBuf>);

impl PendingFile {
    fn write(
        (file, path): (fs::File, PathBuf),
        bytes: &[u8],
        mode: ConfigWriteMode,
    ) -> io::Result<Self> {
        let pending = Self(Some(path));
        // 나중에 선언한 변수부터 정리되므로 쓰기에 실패해도 파일을 지우기 전에 핸들이 닫힘
        let mut file = file;
        file.write_all(bytes)?;
        if mode != ConfigWriteMode::MuteMarkersOnly {
            file.sync_all()?;
        }
        Ok(pending)
    }

    pub(super) fn path(&self) -> &Path {
        self.0.as_deref().unwrap()
    }

    pub(super) fn keep(mut self) {
        self.0.take();
    }
}

impl Drop for PendingFile {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

pub(super) fn write_pending_config(
    destination: &Path,
    bytes: &[u8],
    mode: ConfigWriteMode,
) -> io::Result<PendingFile> {
    let name = destination
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("config.json");
    let pid = std::process::id();
    let mut digits = itoa::Buffer::new();
    let time = digits.format(timestamp().as_nanos());
    let reserved = reserve_unique(
        destination,
        &|i| format!("{name}.{pid}-{time}-{i}.tmp"),
        "could not create a unique config temp path",
    )?;
    PendingFile::write(reserved, bytes, mode)
}

pub(super) fn timestamp() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

pub(super) fn reserve_unique(
    destination: &Path,
    name: &dyn Fn(u32) -> String,
    exhausted: &'static str,
) -> io::Result<(fs::File, PathBuf)> {
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    for index in 0..100 {
        let path = parent.join(name(index));
        match options.open(&path) {
            Ok(file) => return Ok((file, path)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, exhausted))
}

pub(super) fn backup_invalid_config_bytes(path: &Path, bytes: &[u8]) -> io::Result<PendingFile> {
    let prefix = format!("config.invalid-{}", timestamp().as_secs());
    let reserved = reserve_unique(
        path,
        &|i| {
            if i == 0 {
                format!("{prefix}.json")
            } else {
                format!("{prefix}-{i}.json")
            }
        },
        "could not create a unique invalid config backup path",
    )?;
    PendingFile::write(reserved, bytes, ConfigWriteMode::Full)
}
