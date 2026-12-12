use super::codec::{SUPPORTED_VERSIONS, json_error_to_io};
use crate::config::{AppConfig, ThemePreference};
use crate::i18n::Language;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::{fmt, io};

type Record = (&'static [&'static str], &'static str);
const WINDOW_SIZE: Record = (
    &["width", "height"],
    r#"an object such as {"width":800,"height":600}, or null"#,
);
const WINDOW_POSITION: Record = (
    &["x", "y"],
    r#"an object such as {"x":100,"y":100}, or null"#,
);
const TARGET: Record = (
    &["name", "pid", "note", "enabled", "managed_muted"],
    "a registered app object",
);

#[cold]
pub(super) fn decode_or_diagnose(value: &Value, cause: serde_json::Error) -> io::Result<AppConfig> {
    let settings = value
        .as_object()
        .ok_or_else(|| invalid(format_args!("root"), Some(value), "a JSON object"))?;
    let canonical = serde_json::to_vec(value).map_err(json_error_to_io)?;
    serde_json::from_slice(&canonical).map_err(|_| {
        settings
            .iter()
            .find_map(|(name, v)| setting_error(name, v))
            .unwrap_or_else(|| json_error_to_io(cause))
    })
}

fn setting_error(name: &str, value: &Value) -> Option<io::Error> {
    let expected = match name {
        "version" if !value.is_u64() => &format!("one of {SUPPORTED_VERSIONS:?}"),
        "polling_interval_ms" if !value.is_u64() => "an unsigned integer",
        "theme" if !valid_variant::<ThemePreference>(value) => r#""system", "light", or "dark""#,
        "language" if !valid_variant::<Language>(value) => {
            &format!("one of {}", serde_json::to_string(&Language::ALL).unwrap())
        }
        "launch_on_startup"
        | "start_minimized"
        | "hide_to_tray_on_close"
        | "custom_target_order"
            if !value.is_boolean() =>
        {
            "true or false"
        }
        "window_size" if !value.is_null() => {
            return record_error(format_args!("{name}"), value, WINDOW_SIZE);
        }
        "window_position" if !value.is_null() => {
            return record_error(format_args!("{name}"), value, WINDOW_POSITION);
        }
        "targets" => match value.as_array() {
            Some(items) => {
                return items.iter().enumerate().find_map(|(i, target)| {
                    record_error(format_args!("targets[{i}]"), target, TARGET)
                });
            }
            None => "an array of registered apps",
        },
        _ => return None,
    };
    Some(invalid(format_args!("{name}"), Some(value), expected))
}

fn valid_variant<T: DeserializeOwned>(value: &Value) -> bool {
    T::deserialize(value).is_ok()
}

fn record_error(
    path: fmt::Arguments<'_>,
    record: &Value,
    (fields, expected): Record,
) -> Option<io::Error> {
    // Serde는 필드 순서대로 적은 배열도 구조체로 읽음
    let items = record.as_array();
    if !record.is_object() && items.is_none_or(|items| items.len() > fields.len()) {
        return Some(invalid(path, Some(record), expected));
    }
    for (index, &name) in fields.iter().enumerate() {
        let value = record.get(name).or_else(|| record.get(index));
        let expected = match name {
            "name" if !value.is_some_and(Value::is_string) => "a filename string",
            "pid" if value.is_some_and(|v| !v.is_null() && !integer_fits::<u32>(v)) => {
                "an unsigned 32-bit integer or null"
            }
            "note" if value.is_some_and(|v| !v.is_null() && !v.is_string()) => "a string or null",
            "enabled" | "managed_muted" if value.is_some_and(|v| !v.is_boolean()) => {
                "true or false"
            }
            "width" | "height" | "x" | "y" if !value.is_some_and(integer_fits::<i32>) => {
                "a signed 32-bit integer"
            }
            _ => continue,
        };
        return Some(if items.is_some() {
            invalid(format_args!("{path}[{index}]"), value, expected)
        } else {
            invalid(format_args!("{path}.{name}"), value, expected)
        });
    }
    None
}

fn integer_fits<T: TryFrom<i64>>(value: &Value) -> bool {
    value.as_i64().is_some_and(|n| T::try_from(n).is_ok())
}

fn invalid(path: fmt::Arguments<'_>, value: Option<&Value>, expected: &str) -> io::Error {
    // 잘못 입력한 값에도 경로나 메모가 섞일 수 있어 진단 정보에는 자료형만 표시
    let actual = match value {
        None => "<missing>",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "a boolean",
        Some(Value::Number(_)) => "a number",
        Some(Value::String(_)) => "a string",
        Some(Value::Object(_)) => "an object",
        Some(Value::Array(_)) => "an array",
    };
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("config.json: {path} = {actual} (expected {expected})"),
    )
}
