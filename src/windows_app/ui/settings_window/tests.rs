use super::footer::{FOOTER_ACTION_PADDING, FOOTER_GAP, FOOTER_LEFT, calculate_info_layout};
use super::*;
use crate::config::AppConfig;
use crate::windows_app::ui::preferences::{
    COMBO_HEIGHT, HEADING_HEIGHT, THEME_BUTTON_SIZE, centered_top,
};
use crate::windows_app::ui::win32;

fn message_only_settings(initial: Preferences) -> (win32::TestWindow, SettingsWindow) {
    let window = win32::TestWindow::new([0; 4]);
    let controls = window.controls;
    let resources = unsafe { win32::WindowResources::load(controls.instance) };
    let mut view = SettingsWindow::new(initial, resources);
    unsafe { view.create_controls(controls) }.unwrap();
    (window, view)
}

#[test]
fn checkbox_clicks_emit_individual_updates_while_settings_remain_open() {
    use windows::Win32::UI::WindowsAndMessaging::{BN_CLICKED, BN_SETFOCUS};
    let (window, settings) = message_only_settings(Preferences::from(&AppConfig::default()));
    let host = window.controls.hwnd;
    let handles = settings.form.checks.handles;
    let state = RefCell::new(settings);
    let send = |id, notification, source| {
        let reply = state.borrow_mut().command(
            host,
            Command {
                id,
                notification,
                source,
            },
        );
        reply.finish()
    };
    let notify = |index: usize, notification| {
        send(
            BEHAVIOR_CHECK_IDS[index],
            notification as u16,
            handles[index],
        );
    };
    // 창이 열린 사이 외부에서 바꾼 시작 방식은 다른 체크박스를 눌러도 보존
    let mut config = AppConfig {
        start_minimized: false,
        ..AppConfig::default()
    };
    notify(0, BN_SETFOCUS);
    win32::set_checkbox(handles[1], true);
    notify(1, BN_CLICKED);
    win32::set_checkbox(handles[2], false);
    notify(2, BN_CLICKED);
    assert!(!state.borrow().done);
    let updates = std::mem::take(&mut state.borrow_mut().pending_updates);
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
    state.borrow_mut().sync_preferences(host, merged);
    assert_eq!(state.borrow().form.selected(), merged);
    assert!(state.borrow().pending_updates.is_empty());
    win32::set_checkbox(handles[0], true);
    notify(0, BN_CLICKED);
    assert_eq!(
        state.borrow().pending_updates,
        [PreferenceUpdate::StartMinimized(true)]
    );
    state.borrow_mut().pending_updates.clear();
    send(IDCANCEL.0, 0, HWND::default());
    assert!(state.borrow().done && state.borrow().pending_updates.is_empty());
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
        let mut caption = String::new();
        win32::window_text_into(combo, &mut caption);
        assert_eq!(
            caption,
            Language::NATIVE_NAMES[preferences.language.list_index()]
        );
        win32::window_text_into(hwnd, &mut caption);
        assert_eq!(caption, preferences.language.strings().settings_title());
        for (control, expected) in [
            (
                view.footer.folder,
                preferences.language.strings().open_config(),
            ),
            (
                view.footer.github,
                preferences.language.strings().github_repository(),
            ),
        ] {
            assert!(win32::window_text_eq(control, expected));
        }
        assert!(view.pending_updates.is_empty());
    }
}

#[test]
fn paired_settings_controls_share_vertical_centers() {
    assert_eq!(
        centered_top(FORM.theme_row, HEADING_HEIGHT) * 2 + HEADING_HEIGHT,
        centered_top(FORM.theme_row, THEME_BUTTON_SIZE) * 2 + THEME_BUTTON_SIZE
    );
    assert_eq!(
        LANGUAGE_CARD_Y * 2 + LANGUAGE_CARD_HEIGHT,
        centered_top(FORM.language_row, COMBO_HEIGHT) * 2 + COMBO_HEIGHT
    );
}

#[test]
fn footer_groups_actions_and_aligns_the_version_to_the_content_edge() {
    let layout = calculate_info_layout(170, 90, 37);
    let [folder_x, _, folder_width, _] = layout.folder;
    let [github_x, _, github_width, _] = layout.github;
    let [version_x, _, version_width, _] = layout.version;
    assert_eq!(folder_x, FOOTER_LEFT);
    assert_eq!(FOOTER_LEFT + FOOTER_ACTION_PADDING, CONTENT_X);
    assert!(folder_width >= 170 + 2 * FOOTER_ACTION_PADDING);
    assert_eq!(github_x, FOOTER_LEFT + folder_width + FOOTER_GAP);
    assert!(github_x + github_width + FOOTER_GAP <= version_x);
    assert_eq!(version_x + version_width, CONTENT_RIGHT);
}
