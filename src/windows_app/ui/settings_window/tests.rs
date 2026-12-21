use super::footer::{FOOTER_ACTION_PADDING, FOOTER_GAP, FOOTER_LEFT, calculate_info_layout};
use super::*;
use crate::config::AppConfig;
use crate::windows_app::ui::preferences::{COMBO_HEIGHT, HEADING_HEIGHT, centered_top};
use crate::windows_app::ui::win32;

fn message_only_settings(initial: Preferences) -> (win32::TestWindow, SettingsWindow) {
    let window = win32::TestWindow::new([0; 4]);
    let controls = window.controls;
    let resources = unsafe { win32::WindowResources::load(controls.instance) };
    let view = SettingsWindow::create(controls, initial, resources).unwrap();
    (window, view)
}

#[test]
fn checkbox_clicks_emit_individual_updates_while_settings_remain_open() {
    let (window, mut view) = message_only_settings(Preferences::from(&AppConfig::default()));
    let host = window.controls.hwnd;
    let handles = view.form.checks.handles;
    let notify = |view: &mut SettingsWindow, i: usize, event| {
        let wp = BEHAVIOR_CHECK_IDS[i] as usize | ((event as usize) << 16);
        let command = Command::from_message(WPARAM(wp), LPARAM(handles[i].0 as isize));
        assert!(view.command(host, command).finish());
    };
    // 창이 열린 사이 외부에서 바꾼 시작 방식은 다른 체크박스를 눌러도 보존
    let mut config = AppConfig {
        start_minimized: false,
        ..AppConfig::default()
    };
    notify(&mut view, 0, BN_SETFOCUS);
    win32::set_checkbox(handles[1], true);
    notify(&mut view, 1, BN_CLICKED);
    win32::set_checkbox(handles[2], false);
    notify(&mut view, 2, BN_CLICKED);
    assert!(!view.done);
    let updates = std::mem::take(&mut view.pending_updates);
    assert_eq!(
        updates,
        [
            PreferenceUpdate::LaunchOnStartup(true),
            PreferenceUpdate::HideToTrayOnClose(false)
        ]
    );
    for update in updates {
        assert!(update.apply_to(&mut config));
        assert!(!update.apply_to(&mut config));
    }
    assert!(!config.start_minimized && config.launch_on_startup && !config.hide_to_tray_on_close);
    let merged = Preferences::from(&config);
    view.sync_preferences(host, merged);
    assert_eq!(view.form.selected(), merged);
    assert!(view.pending_updates.is_empty());
    win32::set_checkbox(handles[0], true);
    notify(&mut view, 0, BN_CLICKED);
    assert_eq!(
        view.pending_updates,
        [PreferenceUpdate::StartMinimized(true)]
    );
    view.pending_updates.clear();
    let cancel = Command::from_message(WPARAM(IDCANCEL.0 as usize), LPARAM(0));
    assert!(view.command(host, cancel).finish());
    assert!(view.done && view.pending_updates.is_empty());
}

#[test]
fn settings_follow_external_edits_while_the_language_list_is_open() {
    use crate::config::ThemePreference;
    use crate::i18n::Language;
    use windows::Win32::UI::WindowsAndMessaging::{CBN_DROPDOWN, CBN_SELENDCANCEL, GetDlgItem};

    let initial = Preferences::from(&AppConfig {
        theme: ThemePreference::Light,
        ..AppConfig::default()
    });
    let (window, mut view) = message_only_settings(initial);
    let controls = window.controls;
    let combo = unsafe { GetDlgItem(Some(controls.hwnd), ID_SETTINGS_WINDOW_LANGUAGE) }.unwrap();
    let external = Preferences {
        language: Language::Ar,
        theme: ThemePreference::Dark,
        hide_to_tray_on_close: false,
        ..initial
    };
    let notify = |notification| Command {
        id: ID_SETTINGS_WINDOW_LANGUAGE,
        notification: notification as u16,
        source: combo,
    };
    for preferences in [external, initial] {
        let hwnd = controls.hwnd;
        view.form.command(hwnd, notify(CBN_DROPDOWN));
        view.sync_preferences(hwnd, preferences);
        assert_eq!(view.form.command(hwnd, notify(CBN_SELENDCANCEL)), None);
        assert_eq!(view.form.selected(), preferences);
        assert_eq!(view.form.theme.resolved.preference(), preferences.theme);
        let strings = preferences.language.strings();
        let language = Language::NATIVE_NAMES[preferences.language.list_index()];
        for (control, expected) in [
            (combo, language),
            (hwnd, strings.settings_title()),
            (view.footer.folder, strings.open_config()),
            (view.footer.github, strings.github_repository()),
        ] {
            let mut caption = String::new();
            win32::window_text_into(control, &mut caption);
            assert_eq!(caption, expected);
            assert!(win32::window_text_eq(control, expected));
        }
        assert!(view.pending_updates.is_empty());
    }
}

#[test]
fn paired_settings_controls_share_vertical_centers() {
    assert_eq!(
        centered_top(FORM.theme_row, HEADING_HEIGHT) * 2 + HEADING_HEIGHT,
        centered_top(FORM.theme_row, ICON_BUTTON_SIZE) * 2 + ICON_BUTTON_SIZE
    );
    assert_eq!(
        LANGUAGE_CARD_Y * 2 + PREFERENCE_ROW_HEIGHT,
        centered_top(FORM.language_row, COMBO_HEIGHT) * 2 + COMBO_HEIGHT
    );
}

#[test]
fn footer_focus_line_matches_visible_text() {
    use crate::windows_app::ui::drawing::{ink_columns, test_draw, visible_ink};
    use windows::Win32::UI::Controls::ODS_FOCUS;

    let (_window, view) = message_only_settings(Preferences::from(&AppConfig::default()));
    let p = &view.form.theme.palette;
    for (button, color) in [
        (view.footer.folder, p.text),
        (view.footer.github, p.link_hover),
    ] {
        let (mut bitmap, mut draw) = test_draw(button);
        draw.itemState = ODS_FOCUS;
        assert_eq!(view.draw(&draw), Some(true));
        let width = bitmap.stride();
        let pixels = bitmap.pixels();
        let visible = visible_ink(color, p.page);
        let last = pixels
            .chunks_exact(width)
            .rposition(|row| row.iter().any(|&p| visible(p)))
            .unwrap();
        let columns = |rows| ink_columns(rows, width, width, &visible).unwrap();
        let (left, right) = columns(&pixels[..(last + 1 - px(1) as usize) * width]);
        let (start, end) = columns(&pixels[last * width..]);
        assert!(left.abs_diff(start) <= 1 && right.abs_diff(end) <= 1);
    }
}

#[test]
fn footer_groups_actions_and_aligns_the_version_to_the_content_edge() {
    assert_eq!(FOOTER_LEFT + FOOTER_ACTION_PADDING, CONTENT_X);
    for github_text in [90, 120] {
        let layout = calculate_info_layout(170, github_text, 37);
        let [folder_x, _, folder_width, _] = layout.folder;
        let [github_x, _, github_width, _] = layout.github;
        let [version_x, _, version_width, _] = layout.version;
        let gap = github_x - folder_x - folder_width;
        assert_eq!(folder_x, FOOTER_LEFT);
        assert_eq!(folder_width, 170 + 2 * FOOTER_ACTION_PADDING);
        assert_eq!(github_width, github_text + 2 * FOOTER_ACTION_PADDING);
        assert!((FOOTER_GAP / 2..=FOOTER_GAP).contains(&gap));
        assert!(github_x + github_width + gap <= version_x);
        assert_eq!(version_x + version_width, CONTENT_RIGHT);
    }
}
