use super::super::{dialog::BUTTON_HEIGHT, theme::px, win32::TextMeasure};
use super::layout::{ISSUE_MARGIN, WIDTH};
use super::*;

#[test]
fn dialog_height_contains_body_button_and_margins() {
    let layout = MessageLayout::arrange(MessageKind::Info, WIDTH, 0, None, 0, 0);
    assert_eq!(layout.client.1, 24 + 44 + 24 + 32 + 20);
}

#[test]
fn issue_dialog_height_contains_summary_detail_and_actions() {
    let layout = MessageLayout::arrange(MessageKind::Issue, WIDTH, 0, Some(0), 92, 0);
    assert_eq!(layout.client.1, 16 + 28 + 6 + 32 + 14 + 92 + 20 + 32 + 16);
}

#[test]
fn long_diagnostics_shrink_only_the_scrollable_detail_to_fit_the_actions() {
    let kind = MessageKind::Issue;
    let arrange =
        |available| MessageLayout::arrange(kind, WIDTH, px(36), Some(px(48)), 280, available);
    let requested = arrange(0);
    let exact = arrange(px(requested.client.1));
    assert_eq!(exact.client, requested.client);
    let available = px(390) - 1;
    let fitted = arrange(available);
    assert_eq!(fitted.summary, requested.summary);
    assert_eq!(fitted.explanation, requested.explanation);
    assert_eq!(fitted.client.0, requested.client.0);
    assert!((2 * DETAIL_INSET + 1..280).contains(&fitted.detail[3]));
    let bottom = fitted.actions[1] + BUTTON_HEIGHT + ISSUE_MARGIN;
    assert!(px(bottom) <= available && px(bottom + 1) > available);
}

#[test]
fn copyable_config_detail_contains_the_bad_setting_and_its_expected_value() {
    let bytes =
        br#"{"launch_on_startup":"C:\\Users\\Private","targets":[{"name":"other.exe","note":"unrelated memo"}]}"#;
    let error = crate::config::AppConfig::from_file_bytes(bytes)
        .unwrap_err()
        .to_string();
    let detail = diagnostic_detail_text("config-invalid", Some(&error));
    assert_eq!(
        detail,
        format!("{DIAGNOSTIC_APP_VERSION}\r\nissue=config-invalid\r\ndetail={error}")
    );
    assert!(
        detail.contains("launch_on_startup = a string (expected true or false)"),
        "{detail}"
    );
    for private in ["Private", "other.exe", "unrelated memo"] {
        assert!(!detail.contains(private));
    }
}

#[test]
fn diagnostic_without_raw_detail_is_still_copyable() {
    for detail in [None, Some(" \r\n")] {
        assert_eq!(
            diagnostic_detail_text("audio-update-failed", detail),
            format!("{DIAGNOSTIC_APP_VERSION}\r\nissue=audio-update-failed\r\ndetail=unavailable")
        );
    }
}

#[test]
fn fallback_uses_the_same_diagnostics_as_the_copy_button() {
    let mut content = IssueDialogContent {
        title: "Issue",
        summary: "Could not change mute state",
        explanation: Some("Monitoring continues."),
        detail: Some("SetMute failed".into()),
        diagnostic_code: Some("audio-update-failed"),
        allow_ignore: false,
    };
    assert_eq!(
        content.fallback_body(),
        format!(
            "Could not change mute state\n\nMonitoring continues.\n\n{}",
            content.diagnostic().unwrap()
        )
    );
    content.diagnostic_code = None;
    content.explanation = Some("  ");
    content.detail = None;
    assert_eq!(content.fallback_body(), "Could not change mute state");
}

#[test]
fn every_localized_issue_message_fits_its_rounded_text_bounds() {
    let font = UiFont::new(UI_FONT_POINTS);
    let measure = TextMeasure::new(HWND::default(), font.handle());
    let width_px = px(WIDTH - ISSUE_MARGIN) - px(ISSUE_MARGIN);

    for language in Language::ALL {
        let height_px = |text| measure.wrapped_height_px(text, width_px, language.is_rtl());
        for issue in super::super::status::STATUS_ISSUE_PRIORITY_ORDER {
            let message = issue.message(language.strings());
            let summary = height_px(message.summary);
            let explanation = message.explanation.map(height_px);
            let layout =
                MessageLayout::arrange(MessageKind::Issue, WIDTH, summary, explanation, 0, 0);
            let check = |required, [_, y, _, h]: [i32; 4]| {
                assert!(
                    (1..=px(y + h) - px(y)).contains(&required),
                    "{language:?} {issue:?}"
                );
            };
            check(summary, layout.summary);
            if let Some(required) = explanation {
                check(required, layout.explanation);
            }
        }
    }
}
