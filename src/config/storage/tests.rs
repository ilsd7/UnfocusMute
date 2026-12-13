mod display_order;
mod recovery;
mod upgrades;
mod writes;

use super::codec::SMALL_CONFIG_BYTES;
use super::*;
use crate::config::*;
use crate::fixtures::{TestDir, config, raw_target};
use ConfigWriteMode::{Full, MuteMarkersOnly};

impl TestDir {
    fn oversized_file() -> Self {
        let dir = Self::new();
        fs::File::create(dir.config())
            .unwrap()
            .set_len(MAX_CONFIG_FILE_BYTES + 1)
            .unwrap();
        dir
    }

    fn assert_preserved(&self, bytes: impl AsRef<[u8]>) {
        assert_eq!(self.read_config(), bytes.as_ref());
        assert!(self.invalid_backups().is_empty());
    }

    fn assert_version_written(&self) {
        let contents = fs::read_to_string(self.config()).unwrap();
        assert!(contents.contains("\"version\""));
    }

    fn assert_recovered(&self, original: &str) {
        self.assert_version_written();
        let backups = self.invalid_backups();
        assert_eq!(backups.len(), 1);
        assert_eq!(fs::read(&backups[0]).unwrap(), original.as_bytes());
    }

    fn reload(&self) -> AppConfig {
        self.startup_load().config
    }

    fn startup_load(&self) -> AppConfigLoad {
        load_at_startup_from_path(&self.config()).unwrap().unwrap()
    }

    fn load_error(&self) -> io::Error {
        load_existing_from_path(&self.config()).unwrap_err()
    }

    fn assert_startup_and_save_protect_file(
        &self,
        kind: io::ErrorKind,
        original: impl AsRef<[u8]>,
    ) -> io::Error {
        let startup = load_at_startup_from_path(&self.config()).err().unwrap();
        assert_eq!(startup.kind(), kind);
        assert_eq!(self.save(&AppConfig::default()).unwrap_err().kind(), kind);
        self.assert_preserved(original);
        startup
    }

    fn stamp(&self) -> Option<ConfigFileStamp> {
        try_config_file_stamp(&self.config()).unwrap()
    }

    fn snapshot(&self) -> (ConfigFileStamp, Vec<u8>) {
        read_config_snapshot(&self.config()).unwrap().unwrap()
    }

    #[track_caller]
    fn invalid_snapshot(&self) -> (ConfigFileStamp, Vec<u8>) {
        let (stamp, bytes) = self.snapshot();
        let error = AppConfig::from_file_bytes(&bytes).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        (stamp, bytes)
    }

    fn repair_snapshot(&self, stamp: ConfigFileStamp, bytes: &[u8]) -> Option<ConfigSourceStamp> {
        self.guarded_save(&AppConfig::default(), Some(stamp), Some(bytes), Full)
            .unwrap()
    }

    fn guarded_save(
        &self,
        config: &AppConfig,
        stamp: Option<ConfigFileStamp>,
        invalid: Option<&[u8]>,
        mode: ConfigWriteMode,
    ) -> io::Result<Option<ConfigSourceStamp>> {
        config.save_to_path_guarded(&self.config(), stamp, invalid, mode)
    }

    fn round_trip(&self, config: &AppConfig) -> AppConfig {
        self.save(config).unwrap();
        let loaded = self.reload();
        assert_eq!(&loaded, config);
        loaded
    }

    fn set_modified(&self, modified: std::time::SystemTime) {
        fs::File::options()
            .write(true)
            .open(self.config())
            .unwrap()
            .set_modified(modified)
            .unwrap();
    }

    fn save(&self, config: &AppConfig) -> io::Result<()> {
        let (stamp, bytes) = read_config_snapshot(&self.config())?.unzip();
        let invalid = match bytes.as_deref().map(AppConfig::from_file_bytes).transpose() {
            Err(error) if error.kind() == io::ErrorKind::InvalidData => bytes.as_deref(),
            Err(error) => return Err(error),
            Ok(_) => None,
        };
        let written = self.guarded_save(config, stamp, invalid, Full)?;
        assert!(
            written.is_some(),
            "test settings changed during a single write"
        );
        Ok(())
    }
}

fn oversized_config() -> AppConfig {
    AppConfig {
        targets: (0..2_000)
            .map(|index| TargetProcess {
                note: Some("x".repeat(MAX_TARGET_NOTE_CHARS).into()),
                ..raw_target(format!("app{index}.exe"))
            })
            .collect::<Vec<_>>()
            .into(),
        ..AppConfig::default()
    }
}

fn future_config() -> String {
    format!(
        r#"{{"version":{},"start-minimized":"future-mode"}}"#,
        CONFIG_VERSION + 1
    )
}

#[test]
fn config_directory_uses_the_first_nonempty_platform_variable() {
    let roots = [
        ("APPDATA", "UnfocusMute"),
        ("XDG_CONFIG_HOME", "unfocusmute"),
        ("HOME", ".config/unfocusmute"),
        ("USERPROFILE", ".config/unfocusmute"),
    ];
    for windows in [false, true] {
        let roots = &roots[usize::from(!windows)..];
        for mask in 0..1 << roots.len() {
            for missing in [None, Some("")] {
                let present = |i: usize| mask & (1 << i) != 0;
                let first = (0..roots.len()).find(|&i| present(i));
                let mut reads = roots.iter().enumerate();
                let path = config_dir_from_env(windows, |key| {
                    let (i, &(expected, _)) = reads.next().unwrap();
                    assert_eq!(key, expected);
                    if present(i) { Some(key) } else { missing }.map(OsString::from)
                });
                match first {
                    Some(i) => assert_eq!(path.unwrap(), Path::new(roots[i].0).join(roots[i].1)),
                    None => assert_eq!(path.unwrap_err().kind(), io::ErrorKind::NotFound),
                }
                assert_eq!(reads.len(), first.map_or(0, |i| roots.len() - i - 1));
            }
        }
    }
}

#[test]
fn process_names_match_windows_lookup_and_survive_config_reload() {
    let mut config = AppConfig::default();
    let dir = TestDir::new();
    for (name, expected) in [
        ("Game.exe", "game.exe"),
        ("My Game.BIN", "my game.bin"),
        ("My Game.ExE", "my game.exe"),
        (" My Game.ExE", " my game.exe"),
        ("\u{3000}My Game.ExE", "\u{3000}my game.exe"),
        ("Client.v2.X64", "client.v2.x64"),
        ("İsim.exe", "İsim.exe"),
        ("i\u{307}sim.exe", "i\u{307}sim.exe"),
        ("ΟΣ-game.exe", "οσ-game.exe"),
        ("ος-game.exe", "ος-game.exe"),
        #[cfg(windows)]
        ("Straẞe.exe", "straẞe.exe"),
        ("Straße.exe", "straße.exe"),
    ] {
        let path = dir.path().join(name);
        fs::File::create_new(&path).unwrap();
        let key: std::rc::Rc<str> = supported_wide(&path.to_string_lossy()).unwrap().into();
        assert_eq!(key.as_ref(), expected);
        assert!(!crate::engine::TargetRules::new(&config.targets).matches(
            &config.targets,
            &key,
            42
        ));
        for pid in [None, Some(42)] {
            assert!(config.add_normalized_target(key.clone(), pid));
        }
    }
    assert!(!config.add_target("game.exe"));
    dir.round_trip(&config);
    for invalid in [
        ".bin",
        "con.bin",
        "nul.v2.bin",
        "game.bin.",
        "game.bin --play",
    ] {
        assert!(!is_supported_target_process_name(invalid));
        assert!(supported_wide(invalid).is_none());
    }
}

#[test]
fn oversized_config_files_are_preserved_without_json_parsing() {
    let error = TestDir::oversized_file().load_error();
    assert_eq!(error.kind(), io::ErrorKind::FileTooLarge);
    assert!(error.to_string().contains(&format!(
        "{} bytes (limit {MAX_CONFIG_FILE_BYTES} bytes)",
        MAX_CONFIG_FILE_BYTES + 1
    )));
}

#[test]
fn oversized_serialized_config_is_rejected_before_save() {
    let dir = TestDir::new();
    let config = oversized_config();

    let error = dir.save(&config).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(!dir.config().exists());
}

#[test]
fn oversized_save_does_not_move_existing_config_before_size_check() {
    let existing_len = MAX_CONFIG_FILE_BYTES + 1;
    let dir = TestDir::containing(vec![b'x'; existing_len as usize]);
    let config = oversized_config();

    let error = dir
        .guarded_save(&config, dir.stamp(), None, Full)
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(fs::metadata(dir.config()).unwrap().len(), existing_len);
    assert_eq!(dir.invalid_backups().len(), 0);
}

#[test]
fn oversized_config_files_skip_content_fingerprints() {
    let stamp = TestDir::oversized_file().stamp().unwrap();
    assert_eq!(stamp.len, MAX_CONFIG_FILE_BYTES + 1);
    assert!(stamp.fingerprint.is_none());
}

fn supported_wide(input: &str) -> Option<String> {
    normalize_supported_process_name_utf16(&crate::wide::to_wide(input))
}

#[cfg(windows)]
#[test]
fn legacy_pause_requires_an_unambiguous_saved_offer() {
    for (offer, expected) in [
        (r#"{"version":1,"paused":true}"#, Some(true)),
        (
            r#"{"paused":false,"version":1,"target_mute_states":null}"#,
            Some(false),
        ),
        (r#"{"version":1,"version":1,"paused":false}"#, None),
        (r#"{"version":1,"paused":false,"paused":true}"#, None),
        (r#"{"version":2,"paused":true}"#, None),
        (r#"{"version":1,"paused":0}"#, None),
        (
            r#"{"version":1,"paused":true,"target_mute_states":[]}"#,
            None,
        ),
        ("[1,true,null]", Some(true)),
        ("[1,true]", None),
    ] {
        assert_eq!(
            AppConfig::legacy_pause(offer.as_bytes()),
            expected,
            "{offer}"
        );
    }
}
