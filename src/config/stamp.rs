#[cfg(windows)]
mod watch;
#[cfg(windows)]
pub(crate) use watch::ConfigStampCache;

use super::MAX_CONFIG_FILE_BYTES;
use crate::fingerprint::fnv1a;

use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::time::SystemTime;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ConfigFileStamp {
    pub(crate) modified: SystemTime,
    pub(crate) len: u64,
    pub(super) fingerprint: Option<u64>,
}

impl ConfigFileStamp {
    pub(super) fn from_bytes(modified: SystemTime, bytes: &[u8]) -> Self {
        Self {
            modified,
            len: bytes.len() as u64,
            fingerprint: Some(fnv1a(bytes.iter().copied())),
        }
    }
}

pub(super) fn open_if_present(path: &Path) -> io::Result<Option<fs::File>> {
    match fs::File::open(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        result => result.map(Some),
    }
}

pub(super) fn try_config_file_stamp(path: &Path) -> io::Result<Option<ConfigFileStamp>> {
    let Some(file) = open_if_present(path)? else {
        return Ok(None);
    };
    let metadata = file.metadata()?;
    let len = metadata.len();
    let fingerprint = if len <= MAX_CONFIG_FILE_BYTES {
        Some(fnv1a(read_bounded(file, Some(len))?.iter().copied()))
    } else {
        None
    };
    Ok(Some(ConfigFileStamp {
        modified: metadata.modified()?,
        len,
        fingerprint,
    }))
}

pub(super) fn read_bounded(reader: impl Read, expected: Option<u64>) -> io::Result<Vec<u8>> {
    let limit = expected.unwrap_or(MAX_CONFIG_FILE_BYTES);
    let mut bytes = Vec::new();
    reader.take(limit + 1).read_to_end(&mut bytes)?;
    if expected.is_some_and(|len| len != bytes.len() as u64) {
        return Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            "config size changed while reading",
        ));
    }
    Ok(bytes)
}

/// 읽는 사이 파일이 교체됐을 수 있어 같은 경로를 다시 열어 내용을 확인
pub(super) fn snapshot_matches(
    path: &Path,
    expected: Option<(ConfigFileStamp, &[u8])>,
) -> io::Result<bool> {
    match (open_if_present(path)?, expected) {
        (Some(file), Some((stamp, bytes))) => contents_match(file, bytes, Some(stamp)),
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}

pub(super) fn contents_match(
    file: fs::File,
    bytes: &[u8],
    stamp: Option<ConfigFileStamp>,
) -> io::Result<bool> {
    let metadata = file.metadata()?;
    let len = metadata.len();
    if len > MAX_CONFIG_FILE_BYTES || len != bytes.len() as u64 {
        return Ok(false);
    }
    if let Some(stamp) = stamp
        && (stamp.len != len || stamp.modified != metadata.modified()?)
    {
        return Ok(false);
    }
    let current = read_bounded(file, stamp.map(|_| len))?;
    Ok(current == bytes)
}

#[cfg(all(windows, test))]
impl ConfigFileStamp {
    pub(crate) fn for_test() -> Self {
        Self {
            modified: std::time::UNIX_EPOCH,
            len: 2,
            fingerprint: Some(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_retries_size_changes_and_limits_the_read() {
        let mut reader = io::Cursor::new(b"abcdef");
        assert_eq!(
            read_bounded(&mut reader, Some(3)).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(reader.position(), 4);
        assert!(read_bounded(&b"ab"[..], Some(3)).is_err());
    }
}
