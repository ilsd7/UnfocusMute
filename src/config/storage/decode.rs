use super::codec::{SUPPORTED_VERSIONS, check_config_version};
use crate::config::{AppConfig, TargetProcess, ThemePreference, WindowPosition, WindowSize};
use crate::i18n::Language;
mod reader;
use reader::{Kind, read};
use std::{fmt, io, rc::Rc};

// 오류는 입력 순서와 무관하게 설정 이름 순으로 표시
const SETTINGS: &[&str] = &[
    "custom_target_order",
    "hide_to_tray_on_close",
    "language",
    "launch_on_startup",
    "polling_interval_ms",
    "start_minimized",
    "targets",
    "theme",
    "version",
    "window_position",
    "window_size",
];
const TARGET: &[&str] = &["name", "pid", "note", "enabled", "managed_muted"];
const POSITION: &[&str] = &["x", "y"];
const SIZE: &[&str] = &["width", "height"];

pub(super) fn decode(bytes: &[u8]) -> io::Result<AppConfig> {
    let mut verify = false;
    let mut fields = [const { Missing }; SETTINGS.len()];
    let root = read(bytes, Kind::Record(SETTINGS, &mut fields), &mut verify);
    let result = root.and_then(|v| match v {
        Parsed { array: false } => settings(fields, &mut verify),
        other => Err(other.invalid(format_args!("root"), "a JSON object")),
    });
    // 기존 설정과의 호환을 위해 중복 키나 자료형 오류가 있을 때만 무시한 값까지 검사
    if verify
        || result
            .as_ref()
            .is_err_and(|e| e.kind() == io::ErrorKind::InvalidData)
    {
        read(bytes, Kind::Validate, &mut verify)?;
    }
    result
}

fn settings(fields: [Value; SETTINGS.len()], verify: &mut bool) -> io::Result<AppConfig> {
    let mut config = AppConfig::default();
    let mut error = None;
    let mut version = None;
    for (&key, value) in SETTINGS.iter().zip(fields) {
        match (key, value) {
            ("version", Unsigned(n)) => version = Some(n),
            (_, Missing) => {}
            _ if error.is_some() => continue,
            ("custom_target_order", Bool(b)) => config.custom_target_order = b,
            ("launch_on_startup", Bool(b)) => config.launch_on_startup = b,
            ("start_minimized", Bool(b)) => config.start_minimized = b,
            ("hide_to_tray_on_close", Bool(b)) => config.hide_to_tray_on_close = b,
            ("polling_interval_ms", Unsigned(ms)) => config.polling_interval_ms = ms,
            ("language", v) if let Some(language) = v.tag().and_then(Language::from_code) => {
                config.language = language
            }
            ("theme", v) => match v.tag() {
                Some("system") => config.theme = ThemePreference::System,
                Some("light") => config.theme = ThemePreference::Light,
                Some("dark") => config.theme = ThemePreference::Dark,
                _ => error = Some(v.setting_error(key)),
            },
            ("window_position" | "window_size", Null) => {}
            ("window_position", Pair(x, y)) => {
                config.window_position = Some(WindowPosition::new(x, y))
            }
            ("window_size", Pair(w, h)) => config.window_size = Some(WindowSize::new(w, h)),
            ("targets", Rows(rows)) => config.targets = Rc::new(rows),
            (_, Invalid(e)) => error = Some(e),
            (_, other) => error = Some(other.setting_error(key)),
        }
    }
    // 지원하지 않는 버전은 다른 오류가 있어도 자동 복구 대상에서 제외
    if let Some(n) = version {
        *verify |= n > u32::MAX as u64 || error.is_some();
        check_config_version(n)?;
    }
    error.map_or(Ok(config), Err)
}

#[derive(Default)]
enum Value {
    #[default]
    Missing,
    Null,
    Bool(bool),
    Unsigned(u64),
    Signed(i64),
    Float,
    Text(Rc<str>),
    Variant(Rc<str>),
    Object,
    Array,
    Pair(i32, i32),
    Rows(Vec<TargetProcess>),
    Invalid(io::Error),
    Parsed {
        array: bool,
    },
}

use Value::*;

impl Value {
    #[cold]
    fn setting_error(&self, key: &str) -> io::Error {
        let expected = match key {
            "version" => &format!("one of {SUPPORTED_VERSIONS:?}"),
            "polling_interval_ms" => "an unsigned integer",
            "theme" => r#""system", "light", or "dark""#,
            "language" => concat!("one of ", env!("UNFOCUSMUTE_LANGUAGE_CODES")),
            "window_position" => r#"an object such as {"x":100,"y":100}, or null"#,
            "window_size" => r#"an object such as {"width":800,"height":600}, or null"#,
            "targets" => "an array of registered apps",
            _ => "true or false",
        };
        self.invalid(format_args!("{key}"), expected)
    }

    // 사용자 경로나 메모가 노출되지 않도록 진단에는 자료형만 표시
    fn invalid(&self, path: fmt::Arguments<'_>, expected: &str) -> io::Error {
        let actual = match self {
            Missing => "<missing>",
            Null => "null",
            Bool(_) => "a boolean",
            Signed(_) | Unsigned(_) | Float => "a number",
            Text(_) => "a string",
            Array | Rows(_) => "an array",
            Variant(_) | Object => "an object",
            Parsed { .. } | Pair(..) | Invalid(_) => unreachable!(),
        };
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("config.json: {path} = {actual} (expected {expected})"),
        )
    }

    fn tag(&self) -> Option<&str> {
        match self {
            Variant(s) | Text(s) => Some(s),
            _ => None,
        }
    }
}

fn dimensions(values: &[Value], key: &str, fields: &[&str], array: bool) -> Value {
    let mut dims = [0; 2];
    for (i, v) in values.iter().enumerate() {
        let n = match v {
            Unsigned(n) => i32::try_from(*n).ok(),
            Signed(n) => i32::try_from(*n).ok(),
            _ => None,
        };
        let why = "a signed 32-bit integer";
        let Some(n) = n else {
            return Invalid(if array {
                v.invalid(format_args!("{key}[{i}]"), why)
            } else {
                v.invalid(format_args!("{key}.{}", fields[i]), why)
            });
        };
        dims[i] = n;
    }
    Pair(dims[0], dims[1])
}

fn target(values: [Value; TARGET.len()], array: bool, index: usize) -> io::Result<TargetProcess> {
    let bad = |v: &Value, i: usize, what: &str| {
        if array {
            v.invalid(format_args!("targets[{index}][{i}]"), what)
        } else {
            v.invalid(format_args!("targets[{index}].{}", TARGET[i]), what)
        }
    };
    let flag = |value, i, default| match value {
        Missing => Ok(default),
        Bool(b) => Ok(b),
        other => Err(bad(&other, i, "true or false")),
    };
    let [name, pid, note, enabled, muted] = values;
    let Text(name) = name else {
        return Err(bad(&name, 0, "a filename string"));
    };
    let pid = match pid {
        Null | Missing => None,
        Unsigned(n) if let Ok(pid) = u32::try_from(n) => Some(pid),
        _ => return Err(bad(&pid, 1, "an unsigned 32-bit integer or null")),
    };
    let note = match note {
        Null | Missing => None,
        Text(s) => Some(s),
        _ => return Err(bad(&note, 2, "a string or null")),
    };
    Ok(TargetProcess {
        name,
        pid,
        note,
        enabled: flag(enabled, 3, true)?,
        managed_muted: flag(muted, 4, false)?,
        display_order: None,
    })
}

#[cfg(windows)]
impl AppConfig {
    // 구판이 보낸 음소거 기록이 디스크와 다르면 인계 보류
    // 인계 메시지는 설정 파일과 달리 중복 필드를 허용하지 않음
    pub(crate) fn legacy_pause(bytes: &[u8]) -> Option<bool> {
        const FIELDS: &[&str] = &["version", "paused", "target_mute_states"];
        let mut values = [const { Missing }; FIELDS.len()];
        let mut duplicate = false;
        let shape = read(bytes, Kind::Record(FIELDS, &mut values), &mut duplicate).ok()?;
        match (shape, values) {
            (Parsed { array: false }, [Unsigned(1), Bool(paused), Missing | Null])
            | (Parsed { array: true }, [Unsigned(1), Bool(paused), Null])
                if !duplicate =>
            {
                Some(paused)
            }
            _ => None,
        }
    }
}
