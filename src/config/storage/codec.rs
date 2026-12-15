use super::{AppConfig, ConfigFileStamp, ConfigWriteMode, decode};
use crate::config::{CONFIG_VERSION, MAX_CONFIG_FILE_BYTES};
use std::io;

// 이 크기를 넘으면 들여쓰기 없이 저장하고, 파일이 손상돼도 자동 복구로 원본을 덮어쓰지 않음
pub(super) const SMALL_CONFIG_BYTES: usize = 64 * 1024;
// 현재 형식과 정식 배포본에서 쓰던 형식만 지원
pub(super) const SUPPORTED_VERSIONS: [u64; 4] = [3, 4, 7, CONFIG_VERSION as u64];

impl ConfigFileStamp {
    pub(crate) fn decode(&self) -> io::Result<AppConfig> {
        let bytes = self.bytes().ok_or_else(|| file_too_large(self.len))?;
        AppConfig::from_file_bytes(bytes)
    }
}

impl AppConfig {
    pub(crate) fn fits_settings_file(&self) -> bool {
        serialize_config(self, ConfigWriteMode::Full).is_ok()
    }

    pub(crate) fn from_file_bytes(bytes: &[u8]) -> io::Result<Self> {
        checked_file_len(bytes.len() as u64)?;
        let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
        let mut config = decode_config(json).map_err(|error| {
            if bytes.len() > SMALL_CONFIG_BYTES && error.kind() == io::ErrorKind::InvalidData {
                io::Error::new(
                    io::ErrorKind::FileTooLarge,
                    format!(
                        "{error} ({} bytes, automatic recovery limit {SMALL_CONFIG_BYTES} bytes)",
                        bytes.len()
                    ),
                )
            } else {
                error
            }
        })?;
        config.sanitize();
        Ok(config)
    }
}

fn decode_config(bytes: &[u8]) -> io::Result<AppConfig> {
    // Serde는 빈 배열도 기본값으로 채운 구조체로 읽을 수 있음
    if bytes.trim_ascii_start().starts_with(b"[") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "config.json root is an array (expected a JSON object)",
        ));
    }
    let mut config = decode::decode(bytes)?;
    if config.custom_target_order {
        config.set_target_display_order(0..config.targets.len());
    }
    Ok(config)
}

pub(super) fn check_config_version(version: u64) -> io::Result<()> {
    if !SUPPORTED_VERSIONS.contains(&version) {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("unsupported settings version {version} (supported: {SUPPORTED_VERSIONS:?})"),
        ));
    }
    Ok(())
}

pub(super) fn json_error_to_io(error: serde_json::Error) -> io::Error {
    if error.is_syntax() || error.is_eof() {
        return io::Error::new(io::ErrorKind::InvalidData, format!("config.json: {error}"));
    }
    // Serde의 자료형 오류에는 사용자가 입력한 문자열이 그대로 들어갈 수 있음
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!(
            "config.json: invalid value at line {} column {}",
            error.line(),
            error.column()
        ),
    )
}

pub(super) struct SerializedConfig {
    pub(super) bytes: Vec<u8>,
    pub(super) can_reuse_snapshot: bool,
}

pub(super) fn serialize_config(
    source: &AppConfig,
    mode: ConfigWriteMode,
) -> io::Result<SerializedConfig> {
    let mut config = source.clone();
    if mode != ConfigWriteMode::MuteMarkersOnly {
        config.sanitize();
    }
    let sanitized = config == *source;
    let (rows, dense) = config.file_order();
    let can_reuse_snapshot = dense && sanitized;
    let bytes = encode(&config, &rows).map_err(io::Error::other)?;
    if bytes.len() as u64 > MAX_CONFIG_FILE_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "settings would use {} bytes (limit {MAX_CONFIG_FILE_BYTES} bytes)",
                bytes.len()
            ),
        ));
    }
    Ok(SerializedConfig {
        bytes,
        can_reuse_snapshot,
    })
}

fn encode(config: &AppConfig, rows: &[usize]) -> serde_json::Result<Vec<u8>> {
    // JSON 이스케이프와 PID의 추가 자릿수를 빼고도 한도를 넘으면 작은 형식으로 한 번만 저장
    const ROW: usize = "    {\n      \"name\": \"\"\n    },\n".len();
    const NOTE: usize = ",\n      \"note\": \"\"".len();
    const PID: usize = ",\n      \"pid\": 0".len();
    let minimum = config.targets.iter().fold(0, |size, row| {
        size + ROW
            + row.name.len()
            + row.note.as_deref().map_or(0, |note| NOTE + note.len())
            + usize::from(row.pid.is_some()) * PID
    });
    let file = config.on_disk(rows);
    if minimum <= SMALL_CONFIG_BYTES {
        let pretty = serde_json::to_vec_pretty(&file)?;
        if pretty.len() <= SMALL_CONFIG_BYTES {
            return Ok(pretty);
        }
    }
    serde_json::to_vec(&file)
}

#[cfg(test)]
#[test]
fn compact_output_matches_serde_with_whitespace_and_escapes_in_strings() {
    let mut config = AppConfig::default();
    let mut row = crate::fixtures::raw_target("target \"A\".exe");
    row.note = Some(" a  b , a\\, a\\\" b, 한\t글\n\u{a0}".into());
    config.targets_mut().resize(1_000, row);
    assert!(serde_json::to_vec_pretty(&config).unwrap().len() > SMALL_CONFIG_BYTES);
    let written = serialize_config(&config, ConfigWriteMode::MuteMarkersOnly).unwrap();
    assert_eq!(written.bytes, serde_json::to_vec(&config).unwrap());
}

fn file_too_large(len: u64) -> io::Error {
    io::Error::new(
        io::ErrorKind::FileTooLarge,
        format!("config.json is {len} bytes (limit {MAX_CONFIG_FILE_BYTES} bytes)"),
    )
}

pub(super) fn checked_file_len(len: u64) -> io::Result<()> {
    if len > MAX_CONFIG_FILE_BYTES {
        Err(file_too_large(len))
    } else {
        Ok(())
    }
}
