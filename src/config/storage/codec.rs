use super::{AppConfig, ConfigWriteMode, diagnostic};
use crate::config::{CONFIG_VERSION, MAX_CONFIG_FILE_BYTES};
use std::io;

// 이 크기를 넘으면 들여쓰기 없이 저장하고, 파일이 손상돼도 자동 복구로 원본을 덮어쓰지 않음
pub(super) const SMALL_CONFIG_BYTES: usize = 64 * 1024;
// 현재 형식과 정식 배포본에서 쓰던 형식만 지원
pub(super) const SUPPORTED_VERSIONS: [u64; 4] = [3, 4, 7, CONFIG_VERSION as u64];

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
    let mut config = match serde_json::from_slice::<AppConfig>(bytes) {
        Ok(config) => config,
        Err(source_error) => {
            // JSON 값으로 다시 읽으면 중복 키의 마지막 값을 살리고, 버전이나 필드 오류도 구분할 수 있음
            let value: serde_json::Value =
                serde_json::from_slice(bytes).map_err(json_error_to_io)?;
            if let Some(version) = value.get("version").and_then(serde_json::Value::as_u64) {
                check_config_version(version)?;
            }
            diagnostic::decode_or_diagnose(&value, source_error)?
        }
    };
    check_config_version(u64::from(config.version))?;
    if config.custom_target_order {
        config.set_target_display_order(0..config.targets.len());
    }
    Ok(config)
}

fn check_config_version(version: u64) -> io::Result<()> {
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
    if mode == ConfigWriteMode::Full {
        config.sanitize();
    }
    let sanitized = config == *source;
    let can_reuse_snapshot = config.prepare_file_order() && sanitized;
    let mut bytes = serde_json::to_vec_pretty(&config).map_err(io::Error::other)?;
    if bytes.len() > SMALL_CONFIG_BYTES {
        compact_json(&mut bytes);
    }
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

// 큰 설정을 두 번 직렬화하지 않도록 이미 만든 버퍼에서 들여쓰기만 제거
fn compact_json(bytes: &mut Vec<u8>) {
    let mut quoted = false;
    let mut escaped = false;
    bytes.retain(|&byte| {
        if byte == b'"' && !escaped {
            quoted = !quoted;
        }
        escaped = quoted && byte == b'\\' && !escaped;
        quoted || !byte.is_ascii_whitespace()
    });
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

pub(super) fn checked_file_len(len: u64) -> io::Result<()> {
    if len > MAX_CONFIG_FILE_BYTES {
        Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            format!("config.json is {len} bytes (limit {MAX_CONFIG_FILE_BYTES} bytes)"),
        ))
    } else {
        Ok(())
    }
}
