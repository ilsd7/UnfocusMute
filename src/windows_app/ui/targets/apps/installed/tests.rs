use super::*;

#[test]
fn reads_executable_paths_without_interpreting_arguments_or_icon_numbers() {
    for (value, command, expected) in [
        (r#""C:\A B\game.exe" "%1""#, true, r"C:\A B\game.exe"),
        (r"C:\Apps\game.exe -open %1", true, r"C:\Apps\game.exe"),
        (
            r#""D:\My Games\game.exe",-10"#,
            false,
            r"D:\My Games\game.exe",
        ),
        (r"C:\A B\game.exe,1", false, r"C:\A B\game.exe"),
        (
            r"C:\Apps\launcher.exe game.exe",
            true,
            r"C:\Apps\launcher.exe",
        ),
    ] {
        assert_eq!(executable(value, command), Some(expected));
    }
    assert_eq!(executable(r#""C:\Unclosed.exe"#, true), None);
}

#[test]
fn display_records_match_the_full_basename_and_only_recognized_suffixes() {
    let path = display_path(r"D:\Games\Example-Win64-Shipping.EXE.FriendlyAppName").unwrap();
    assert_eq!(file_name(path), "example-win64-shipping.exe");
    assert_eq!(
        display_path(r"C:\music.exe.ApplicationCompany"),
        Some(r"C:\music.exe")
    );
    assert_eq!(display_path(r"C:\music.exe.other"), None);
}

#[test]
fn stale_and_duplicate_entries_do_not_hide_a_unique_candidate() {
    let mut candidate = Candidate::Missing;
    candidate.consider(r"D:\old\game.exe", |_| false);
    candidate.consider(r"C:\Games\Game.exe", |_| true);
    candidate.consider(r"c:\games\game.exe", |_| panic!("already checked"));
    assert!(matches!(candidate, Candidate::Unique(_)));
    candidate.consider(r"D:\Games\Game.exe", |_| true);
    assert!(matches!(candidate, Candidate::Ambiguous));
}
