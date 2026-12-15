use super::*;

fn supported_wide(input: &str) -> Option<String> {
    normalize_supported_process_name_utf16(&crate::wide::to_wide(input))
}

fn registered_name(value: &str) -> Option<std::rc::Rc<str>> {
    let mut name = value.into();
    normalize_process_name(&mut name)?;
    Some(name)
}

#[test]
fn stored_names_accept_image_paths_and_pasted_names() {
    for (input, expected) in [
        (r"C:\Games\Example.EXE", Some("example.exe")),
        (r#"C:\Games\"Example.EXE""#, Some("example.exe")),
        (r#"C:\Games\ "Example.EXE" "#, Some("example.exe")),
        ("  game.exe  ", Some("game.exe")),
        (r#""C:\Games\ game.exe""#, Some(" game.exe")),
        (" Game.EXE", Some(" game.exe")),
        (r#""MIXER.EXE""#, Some("mixer.exe")),
        ("C:/Tools/player.exe", Some("player.exe")),
        ("  \"Mixer.EXE\"  ", Some("mixer.exe")),
        ("ÄPP.EXE", Some("äpp.exe")),
        ("bad\0/path/game.exe", None),
        ("bad\0\\game.exe", None),
        ("", None),
    ] {
        assert_eq!(registered_name(input).as_deref(), expected, "{input}");
    }
    for invalid in [
        r#"bad"game.exe"#,
        r#"C:\Games\bad"game.exe"#,
        "bad:game.exe",
        "bad*game.exe",
        "bad|game.exe",
        "bad\tgame.exe",
    ] {
        assert!(registered_name(invalid).is_none(), "{invalid}");
        assert!(supported_wide(invalid).is_none(), "{invalid}");
    }
    assert!(is_normalized_process_name("äpp.exe"));
    assert!(!is_normalized_process_name("Äpp.exe"));
}

#[test]
fn manual_process_names_accept_only_direct_file_names() {
    let plain = normalize_manual_process_name("  Game.EXE  ").unwrap();
    let quoted = normalize_manual_process_name(r#""Game.EXE""#).unwrap();
    let command_line = normalize_manual_process_name("game.exe --fullscreen").unwrap();

    assert_eq!(plain, "game.exe");
    assert_eq!(quoted, "game.exe");
    assert_eq!(
        normalize_manual_process_name(r#"" Game.EXE""#).unwrap(),
        " game.exe"
    );
    assert!(is_supported_normalized_target_process_name(&plain));
    assert!(is_supported_normalized_target_process_name(&quoted));
    assert!(!is_supported_normalized_target_process_name(&command_line));
    assert_eq!(normalize_manual_process_name(r"C:\Games\Game.EXE"), None);
    assert_eq!(
        normalize_manual_process_name(r#""C:\Games\Game.EXE" --fullscreen"#),
        None
    );
}

#[test]
fn accepts_only_supported_utf16_process_names() {
    assert_eq!(
        supported_wide(r"C:\Games\Example.EXE").as_deref(),
        Some("example.exe")
    );
    for input in [
        "System",
        ".EXE",
        "NUL.EXE",
        "CON.any.EXE",
        "CONOUT$.EXE",
        r#""Game.EXE""#,
    ] {
        assert!(supported_wide(input).is_none(), "{input}");
    }
}

#[test]
fn utf16_names_lowercase_letters_independently() {
    for (name, expected) in [
        ("게임.EXE", "게임.exe"),
        ("Game-테스트-ÉDITION.EXE", "game-테스트-édition.exe"),
        ("東京🎧.EXE", "東京🎧.exe"),
        ("ΟΣ.EXE", "οσ.exe"),
        ("ΟΣΑ.BIN", "οσα.bin"),
        ("İSTANBUL.EXE", "İstanbul.exe"),
        ("i\u{307}STANBUL.EXE", "i\u{307}stanbul.exe"),
    ] {
        assert_eq!(supported_wide(name).as_deref(), Some(expected), "{name}");
    }
    let malformed = [0xd800, 0x2e, u16::from(b'A'), 0];
    assert_eq!(normalize_supported_process_name_utf16(&malformed), None);
    assert_eq!(supported_wide("�.A").as_deref(), Some("�.a"));
}

#[test]
fn normalized_names_reuse_the_input_storage() {
    let mut name = std::rc::Rc::<str>::from("game.exe");
    let ptr = name.as_ptr();
    assert_eq!(normalize_process_name(&mut name).unwrap().as_ptr(), ptr);
    assert!(matches!(
        normalized_name("game.exe"),
        Some(Cow::Borrowed("game.exe"))
    ));
}

#[test]
fn normalized_and_supported_names_obey_windows_file_rules() {
    assert!(is_normalized_process_name("game.exe"));
    for input in ["Game.EXE", r"C:\Games\game.exe", "game.exe\0"] {
        assert!(!is_normalized_process_name(input), "{input}");
    }
    for name in [
        "game.exe",
        "com0.exe",
        "com10.exe",
        "game².exe",
        "console.exe",
    ] {
        assert!(is_supported_target_process_name(name), "{name}");
    }
    for name in [
        "Game.EXE",
        ".exe",
        "system",
        "game.exe.",
        "con.exe",
        "nul.exe",
        "com1.exe",
        "lpt9.exe",
        "com¹.exe",
        "lpt².backup.exe",
        "com³.exe",
        "con.any.exe",
        "conin$.exe",
        "conout$.any.exe",
    ] {
        assert!(!is_supported_target_process_name(name), "{name}");
    }
}
