use crate::config::{AppConfig, TargetProcess, normalize_process_name, normalize_target_note};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub(crate) struct TestDir(PathBuf);

#[cfg(windows)]
pub(crate) fn before_process_exit<T>(run: impl FnOnce(u32) -> T) -> T {
    use std::io::Write;
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows::Win32::System::Threading::CREATE_NO_WINDOW;

    let mut child = Command::new("cmd.exe")
        .args(["/D", "/Q", "/C", "set /p UNFOCUSMUTE_TEST_DONE="])
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let result = run(child.id());
    child.stdin.take().unwrap().write_all(b"done\r\n").unwrap();
    assert!(child.wait().unwrap().success());
    result
}

impl TestDir {
    pub(crate) fn containing(bytes: impl AsRef<[u8]>) -> Self {
        let dir = Self::new();
        dir.write_config(bytes);
        dir
    }

    pub(crate) fn new() -> Self {
        let base = std::env::temp_dir();
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        for index in 0..100 {
            let path = base.join(format!(
                "unfocusmute-test-{}-{timestamp}-{index}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create test directory: {error}"),
            }
        }
        panic!("could not create a unique test directory");
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn config(&self) -> PathBuf {
        self.0.join("config.json")
    }

    pub(crate) fn invalid_backups(&self) -> Vec<PathBuf> {
        fs::read_dir(self.path())
            .unwrap()
            .map(Result::unwrap)
            .filter(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("config.invalid-")
            })
            .map(|entry| entry.path())
            .collect()
    }

    pub(crate) fn read_config(&self) -> Vec<u8> {
        fs::read(self.config()).unwrap()
    }

    pub(crate) fn write_config(&self, bytes: impl AsRef<[u8]>) {
        fs::write(self.config(), bytes).unwrap();
    }

    pub(crate) fn write_file(&self, name: &str, bytes: impl AsRef<[u8]>) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl AppConfig {
    pub(crate) fn add_target(&mut self, name: impl Into<String>) -> bool {
        self.add_test_target(name.into(), None)
    }

    pub(crate) fn add_pid_target(&mut self, name: impl Into<String>, pid: u32) -> bool {
        self.add_test_target(name.into(), Some(pid))
    }

    pub(crate) fn add_test_target(&mut self, name: String, pid: Option<u32>) -> bool {
        let mut name = Rc::from(name);
        normalize_process_name(&mut name).is_some() && self.add_normalized_target(name, pid)
    }

    pub(crate) fn set_target_note_at(&mut self, index: usize, text: &str) -> bool {
        self.set_normalized_note_at(index, &normalize_target_note(text).as_deref().map(Rc::from))
    }
}

pub(crate) fn target(name: &str) -> TargetProcess {
    assert!(crate::config::is_supported_target_process_name(name));
    raw_target(name)
}

pub(crate) fn pid_target(name: &str, pid: u32) -> TargetProcess {
    assert_ne!(pid, 0);
    TargetProcess {
        pid: Some(pid),
        ..target(name)
    }
}

pub(crate) fn raw_target(name: impl Into<String>) -> TargetProcess {
    TargetProcess {
        name: std::rc::Rc::from(name.into()),
        pid: None,
        note: None,
        enabled: true,
        display_order: None,
        managed_muted: false,
    }
}

pub(crate) fn config(names: &[&str]) -> AppConfig {
    let mut config = AppConfig::default();
    for &name in names {
        assert!(config.add_target(name));
    }
    config
}
