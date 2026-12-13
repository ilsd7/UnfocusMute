use super::{ConfigFileStamp, ConfigWriteMode, snapshot_matches};
use std::path::Path;
use std::{fs, io};
#[cfg(windows)]
use {
    super::{
        read_config_file,
        staged_file::{reserve_unique, timestamp},
    },
    crate::wide::path_to_wide,
    std::{borrow::Cow, path::PathBuf},
    windows::Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS},
        Storage::FileSystem::{MOVEFILE_WRITE_THROUGH, MoveFileExW, ReplaceFileW},
    },
    windows::core::PCWSTR,
};

#[cfg(windows)]
fn preserved_config_error(context: impl std::fmt::Display, backup: &Path) -> io::Error {
    // 오류 상세를 이슈에 붙여 넣어도 사용자 폴더 경로가 드러나지 않도록 파일명만 표시
    let name = backup.file_name().unwrap_or_default().to_string_lossy();
    io::Error::other(format!("{context} in the settings folder as {name}"))
}

#[cfg(windows)]
fn previous_config_preserved(error: impl std::fmt::Display, backup: &Path) -> io::Error {
    preserved_config_error(format_args!("{error}; previous settings preserved"), backup)
}

#[cfg(windows)]
pub(super) fn commit_file(
    temp: &Path,
    path: &Path,
    expected: Option<ConfigFileStamp>,
    written: &[u8],
    mode: ConfigWriteMode,
) -> io::Result<bool> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows::Win32::Storage::FileSystem::{FILE_SHARE_DELETE, FILE_SHARE_READ};
    let Some(expected) = expected else {
        let flags = if mode != ConfigWriteMode::MuteMarkersOnly {
            MOVEFILE_WRITE_THROUGH
        } else {
            Default::default()
        };
        let occupied = [
            ERROR_ALREADY_EXISTS.to_hresult(),
            ERROR_FILE_EXISTS.to_hresult(),
        ];
        return match move_file(temp, path, flags) {
            Ok(()) => Ok(true),
            Err(error) if occupied.contains(&error.code()) => Ok(false),
            Err(error) => Err(io::Error::other(format!(
                "MoveFileExW: HRESULT 0x{:08X}",
                error.code().0
            ))),
        };
    };
    // 파일에 직접 쓰는 건 막아도 다른 편집기가 파일을 통째로 바꿀 수 있음
    let guard = fs::OpenOptions::new()
        .read(true)
        .share_mode((FILE_SHARE_READ | FILE_SHARE_DELETE).0)
        .open(path);
    let guard = match guard {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let previous = exchange_file(path, temp)?;
    drop(guard);
    if !snapshot_matches(&previous, Some(&expected)).unwrap_or(false) {
        restore_external_config(path, previous, written)?;
        return Ok(false);
    }
    if mode != ConfigWriteMode::MuteMarkersOnly {
        // ReplaceFile 성공만으로는 디스크 기록까지 끝났다는 보장이 없음
        fs::OpenOptions::new()
            .write(true)
            .open(path)
            .and_then(|file| file.sync_all())
            .map_err(|error| previous_config_preserved(error, &previous))?;
    }
    let _ = fs::remove_file(previous);
    Ok(true)
}

#[cfg(windows)]
pub(super) fn restore_external_config(
    path: &Path,
    mut previous: PathBuf,
    written: &[u8],
) -> io::Result<()> {
    let read = |path: &Path| read_config_file(fs::File::open(path)?).map(|(_, bytes)| bytes);
    let matches =
        |path: &Path, bytes: &[u8]| super::contents_match(fs::File::open(path)?, bytes, None);
    let preserved = |e: io::Error, backup: &Path| {
        preserved_config_error(format_args!("{e}; external settings preserved"), backup)
    };
    let mut published = Cow::Borrowed(written);
    for _ in 0..3 {
        // 편집기가 이미 다시 저장했다면 그 파일이 다음 병합의 기준
        if !matches(path, &published).map_err(|e| preserved(e, &previous))? {
            let _ = fs::remove_file(previous);
            return Ok(());
        }
        let restoring = read(&previous);
        let displaced = exchange_file(path, &previous).map_err(|e| preserved(e, &previous))?;
        if matches(&displaced, &published).map_err(|e| preserved(e, &displaced))? {
            let _ = fs::remove_file(displaced);
            return Ok(());
        }
        // 교체하는 순간 들어온 편집본은 방금 만든 백업에 있음
        previous = displaced;
        let Ok(bytes) = restoring else { break };
        published = Cow::Owned(bytes);
    }
    Err(preserved_config_error(
        "another config edit was preserved",
        &previous,
    ))
}

#[cfg(windows)]
pub(super) fn exchange_file(destination: &Path, replacement: &Path) -> io::Result<PathBuf> {
    use windows::Win32::Foundation::ERROR_UNABLE_TO_MOVE_REPLACEMENT_2;
    let mut digits = itoa::Buffer::new();
    let nonce = digits.format(timestamp().as_nanos());
    let (reservation, previous) = reserve_unique(
        destination,
        &|i| format!("config.previous-{nonce}-{i}.json"),
        "could not reserve the previous config",
    )?;
    drop(reservation);
    let result = unsafe {
        ReplaceFileW(
            PCWSTR(path_to_wide(destination).as_ptr()),
            PCWSTR(path_to_wide(replacement).as_ptr()),
            PCWSTR(path_to_wide(&previous).as_ptr()),
            Default::default(),
            None,
            None,
        )
    };
    if let Err(error) = result {
        let detail = format!("ReplaceFileW: HRESULT 0x{:08X}", error.code().0);
        if error.code() == ERROR_UNABLE_TO_MOVE_REPLACEMENT_2.to_hresult() {
            // 이 오류가 나면 원본은 이미 백업 경로에 있는 상태
            if move_file(&previous, destination, MOVEFILE_WRITE_THROUGH).is_err() {
                return Err(previous_config_preserved(detail, &previous));
            }
        } else {
            let _ = fs::remove_file(&previous);
        }
        return Err(io::Error::other(detail));
    }
    Ok(previous)
}

#[cfg(windows)]
fn move_file(
    source: &Path,
    destination: &Path,
    flags: windows::Win32::Storage::FileSystem::MOVE_FILE_FLAGS,
) -> windows::core::Result<()> {
    unsafe {
        MoveFileExW(
            PCWSTR(path_to_wide(source).as_ptr()),
            PCWSTR(path_to_wide(destination).as_ptr()),
            flags,
        )
    }
}

#[cfg(not(windows))]
pub(super) fn commit_file(
    temp: &Path,
    path: &Path,
    expected: Option<ConfigFileStamp>,
    _: &[u8],
    _: ConfigWriteMode,
) -> io::Result<bool> {
    if !snapshot_matches(path, expected.as_ref())? {
        return Ok(false);
    }
    fs::rename(temp, path)?;
    Ok(true)
}
