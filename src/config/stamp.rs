#[cfg(windows)]
mod watch;
#[cfg(windows)]
pub(crate) use watch::ConfigStampCache;

use super::MAX_CONFIG_FILE_BYTES;

use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::rc::Rc;
use std::time::SystemTime;

#[derive(Clone, Eq, PartialEq)]
pub(crate) struct ConfigFileStamp {
    pub(crate) modified: SystemTime,
    pub(crate) len: u64,
    // 크기 상한 이내에서는 해시 충돌 없이 정확히 대조하고 마지막으로 읽거나 쓴 버퍼를 공유
    pub(super) contents: Option<Rc<Vec<u8>>>,
}

impl std::fmt::Debug for ConfigFileStamp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigFileStamp")
            .field("modified", &self.modified)
            .field("len", &self.len)
            .finish_non_exhaustive()
    }
}

impl ConfigFileStamp {
    pub(crate) fn bytes(&self) -> Option<&[u8]> {
        Some(self.contents.as_ref()?.as_slice())
    }

    pub(super) fn from_bytes(modified: SystemTime, bytes: Vec<u8>) -> Self {
        Self {
            modified,
            len: bytes.len() as u64,
            contents: Some(Rc::new(bytes)),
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
    let contents = (len <= MAX_CONFIG_FILE_BYTES)
        .then(|| read_bounded(file, len, true).map(Rc::new))
        .transpose()?;
    Ok(Some(ConfigFileStamp {
        modified: metadata.modified()?,
        len,
        contents,
    }))
}

pub(super) fn read_bounded(reader: impl Read, len: u64, exact: bool) -> io::Result<Vec<u8>> {
    // 메타데이터로 한 번만 할당하고, 읽는 동안 파일이 커져도 상한 다음 한 바이트에서 멈춤
    let limit = if exact { len } else { MAX_CONFIG_FILE_BYTES };
    let mut bytes = Vec::with_capacity(len.min(MAX_CONFIG_FILE_BYTES) as usize + 1);
    reader.take(limit + 1).read_to_end(&mut bytes)?;
    if exact && len != bytes.len() as u64 {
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
    expected: Option<&ConfigFileStamp>,
) -> io::Result<bool> {
    match (open_if_present(path)?, expected) {
        (Some(file), Some(stamp)) if let Some(bytes) = &stamp.contents => {
            contents_match(file, bytes, Some(stamp))
        }
        (None, None) => Ok(true),
        _ => Ok(false),
    }
}

pub(super) fn contents_match(
    file: fs::File,
    bytes: &[u8],
    stamp: Option<&ConfigFileStamp>,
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
    let current = read_bounded(file, len, stamp.is_some())?;
    Ok(current == bytes)
}

#[cfg(all(windows, test))]
impl ConfigFileStamp {
    pub(crate) fn for_test(bytes: &[u8]) -> Self {
        Self::from_bytes(std::time::UNIX_EPOCH, bytes.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_retries_size_changes_and_limits_the_read() {
        let mut reader = io::Cursor::new(b"abcdef");
        assert_eq!(
            read_bounded(&mut reader, 3, true).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(reader.position(), 4);
        assert!(read_bounded(&b"ab"[..], 3, true).is_err());
    }
}
