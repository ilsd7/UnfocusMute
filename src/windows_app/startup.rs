use crate::config::AppConfig;
use crate::windows_app::error::{AppError, Result};
use std::env;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS, WIN32_ERROR,
};
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_SZ, RRF_NOEXPAND, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
    RegSetKeyValueW,
};
use windows::core::{PCWSTR, w};

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const VALUE: PCWSTR = w!("UnfocusMute");
const MAX_RUN_COMMAND_UNITS: usize = 260;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum StartupSetting {
    Disabled,
    Visible,
    Minimized,
}

impl From<&AppConfig> for StartupSetting {
    fn from(config: &AppConfig) -> Self {
        match (config.launch_on_startup, config.start_minimized) {
            (false, _) => Self::Disabled,
            (true, false) => Self::Visible,
            (true, true) => Self::Minimized,
        }
    }
}

pub(super) fn set_launch_on_startup(setting: StartupSetting) -> Result<()> {
    let enabled = setting != StartupSetting::Disabled;
    let command = if enabled {
        let exe =
            env::current_exe().map_err(|error| format!("resolve current executable: {error}"))?;
        Some(startup_command(&exe, setting == StartupSetting::Minimized)?)
    } else {
        None
    };
    let expected = command.as_deref();
    if startup_value_matches(expected, |buffer, size| unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN_KEY,
            VALUE,
            RRF_RT_REG_SZ | RRF_NOEXPAND,
            None,
            buffer.map(|units| units.as_mut_ptr().cast()),
            Some(size),
        )
    }) {
        return Ok(());
    }
    let (operation, result) = unsafe {
        match expected {
            Some(units) => (
                "RegSetKeyValueW",
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN_KEY,
                    VALUE,
                    REG_SZ.0,
                    Some(units.as_ptr().cast()),
                    size_of_val(units) as u32,
                ),
            ),
            None => (
                "RegDeleteKeyValueW",
                RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, VALUE),
            ),
        }
    };
    if result == ERROR_SUCCESS || (expected.is_none() && value_is_missing(result)) {
        Ok(())
    } else {
        Err(AppError::from(format!(
            "{operation} (launch_on_startup={enabled}) failed with Win32 error {}",
            result.0
        )))
    }
}

fn value_is_missing(result: WIN32_ERROR) -> bool {
    matches!(result, ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND)
}

fn startup_value_matches(
    expected: Option<&[u16]>,
    read: impl FnOnce(Option<&mut [u16]>, &mut u32) -> WIN32_ERROR,
) -> bool {
    let mut size = 0;
    let Some(expected) = expected else {
        return value_is_missing(read(None, &mut size));
    };
    let mut buffer = [0; MAX_RUN_COMMAND_UNITS + 1];
    let existing = &mut buffer[..expected.len()];
    size = size_of_val(existing) as u32;
    read(Some(existing), &mut size) == ERROR_SUCCESS
        && size as usize == size_of_val(expected)
        && existing == expected
}

fn startup_command(exe: &Path, start_minimized: bool) -> Result<Vec<u16>> {
    let suffix = if start_minimized {
        "\" --minimized\0"
    } else {
        "\"\0"
    };
    let command: Vec<_> = std::iter::once(u16::from(b'"'))
        .chain(exe.as_os_str().encode_wide())
        .chain(suffix.encode_utf16())
        .collect();
    // 자동 실행 명령은 끝의 NUL을 빼고 UTF-16 코드 단위 260개까지. 레지스트리에는 더 긴 값도 저장됨
    let units = command.len() - 1;
    if units > MAX_RUN_COMMAND_UNITS {
        return Err(AppError::from(format!(
            "auto-start command is {units} UTF-16 units (Windows Run limit {MAX_RUN_COMMAND_UNITS}). Move UnfocusMute to a shorter folder path."
        )));
    }
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_matching_or_absent_run_value_requires_only_a_query() {
        let command = startup_command(Path::new(r"C:\UnfocusMute.exe"), false).unwrap();
        assert!(startup_value_matches(Some(&command), |buffer, size| {
            assert_eq!(*size as usize, size_of_val(command.as_slice()));
            buffer.unwrap().copy_from_slice(&command);
            ERROR_SUCCESS
        }));
        assert!(!startup_value_matches(Some(&command), |buffer, size| {
            buffer.unwrap().copy_from_slice(&command);
            *size -= 1;
            ERROR_SUCCESS
        }));
        for missing in [ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND] {
            assert!(startup_value_matches(None, |buffer, _| {
                assert!(buffer.is_none());
                missing
            }));
            assert!(!startup_value_matches(Some(&command), |_, _| missing));
        }
        assert!(!startup_value_matches(None, |_, _| ERROR_SUCCESS));
        assert!(!startup_value_matches(Some(&command), |_, _| ERROR_SUCCESS));
        assert!(!startup_value_matches(Some(&command), |_, _| {
            windows::Win32::Foundation::ERROR_ACCESS_DENIED
        }));
    }

    #[test]
    fn startup_command_encodes_the_quoted_path_and_optional_argument_as_reg_sz() {
        for (minimized, args) in [(false, ""), (true, " --minimized")] {
            for path in [
                r"C:\Program Files\UnfocusMute.exe",
                r"C:\게임🎮\UnfocusMute-v2.0.0.exe",
            ] {
                let expected: Vec<_> = format!("\"{path}\"{args}\0").encode_utf16().collect();
                assert_eq!(
                    startup_command(Path::new(path), minimized).unwrap(),
                    expected
                );
            }
            let fixed_units = format!("\"🎮.exe\"{args}").encode_utf16().count();
            let path = format!("{}🎮.exe", "x".repeat(260 - fixed_units));
            let command = startup_command(Path::new(&path), minimized).unwrap();
            assert_eq!(size_of_val(command.as_slice()), (260 + 1) * 2);
            assert!(startup_command(Path::new(&format!("x{path}")), minimized).is_err());
        }
    }

    #[test]
    fn startup_command_preserves_unpaired_utf16_path_units() {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        let path = OsString::from_wide(&[0xd800]);
        assert_eq!(
            startup_command(Path::new(&path), false).unwrap(),
            [u16::from(b'"'), 0xd800, u16::from(b'"'), 0],
        );
    }
}
