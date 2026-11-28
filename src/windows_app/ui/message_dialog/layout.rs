use super::super::{
    constants::{
        ID_INFO_DIALOG_OK, ID_ISSUE_DIALOG_COPY, ID_ISSUE_DIALOG_IGNORE, ID_ISSUE_DIALOG_OK,
    },
    dialog::{BUTTON_HEIGHT, DialogButtons},
    theme::{UiFont, logical_px_covering, logical_span_covering, px},
    win32::TextMeasure,
};
use super::IssueDialogContent;
use crate::i18n::Language;
use windows::Win32::Foundation::HWND;

pub(super) const DETAIL_INSET: i32 = 2;
pub(super) const ISSUE_MARGIN: i32 = 16;
pub(super) const WIDTH: i32 = 560;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum MessageKind {
    Info,
    Issue,
}

impl MessageKind {
    fn margins(self) -> (i32, i32, i32, i32) {
        match self {
            Self::Info => (28, 24, 20, 24),
            Self::Issue => (ISSUE_MARGIN, ISSUE_MARGIN, ISSUE_MARGIN, 20),
        }
    }

    pub(super) fn ok_id(self) -> i32 {
        match self {
            Self::Info => ID_INFO_DIALOG_OK,
            Self::Issue => ID_ISSUE_DIALOG_OK,
        }
    }
}

pub(super) struct MessageLayout {
    pub(super) client: (i32, i32),
    pub(super) summary: [i32; 4],
    pub(super) explanation: [i32; 4],
    pub(super) detail: [i32; 4],
    pub(super) actions: [i32; 4],
}

impl MessageLayout {
    pub(super) fn measure(
        parent: HWND,
        font: &UiFont,
        language: Language,
        kind: MessageKind,
        content: &IssueDialogContent,
        detail: Option<&str>,
        available_pixels: i32,
    ) -> (Self, DialogButtons) {
        let strings = language.strings();
        let measure = TextMeasure::new(parent, font.handle());
        let limit = |shown| if shown { i32::MAX } else { 0 };
        let ok_limit = if kind == MessageKind::Info {
            150
        } else {
            i32::MAX
        };
        let buttons = DialogButtons::measure(
            &measure,
            [
                (
                    ID_ISSUE_DIALOG_IGNORE,
                    strings.dialog_ignore(),
                    limit(content.allow_ignore),
                ),
                (
                    ID_ISSUE_DIALOG_COPY,
                    strings.dialog_copy(),
                    limit(detail.is_some()),
                ),
                (kind.ok_id(), strings.dialog_ok(), ok_limit),
            ],
        );
        let (margin, _, _, _) = kind.margins();
        let width = WIDTH.max(2 * margin + buttons.minimum_width());
        let text_width_px = px(width - margin) - px(margin);
        let height_px = |text, rtl| measure.wrapped_height_px(text, text_width_px, rtl);
        let rtl = language.is_rtl();
        let summary_px = height_px(content.summary, rtl);
        let explanation_px = content.explanation().map(|text| height_px(text, rtl));
        let detail = detail.map_or(0, |text| {
            logical_px_covering(height_px(text, false))
                .saturating_add(18)
                .clamp(92, 280)
        });
        let layout = Self::arrange(
            kind,
            width,
            summary_px,
            explanation_px,
            detail,
            available_pixels,
        );
        (layout, buttons)
    }

    pub(super) fn arrange(
        kind: MessageKind,
        width: i32,
        summary_px: i32,
        explanation_px: Option<i32>,
        mut detail: i32,
        available_pixels: i32,
    ) -> Self {
        let (margin, top, bottom, action_gap) = kind.margins();
        let body = |y, height| [margin, y, width - 2 * margin, height];
        let summary_min = if kind == MessageKind::Info { 44 } else { 28 };
        let summary = logical_span_covering(top, summary_px).max(summary_min);
        let explanation_top = top + summary + 6;
        let (explanation, body_bottom) = if let Some(height_px) = explanation_px {
            let height = logical_span_covering(explanation_top, height_px).max(32);
            (height, explanation_top + height)
        } else {
            (0, top + summary)
        };
        let detail_gap = if detail > 0 { 14 } else { 0 };
        let fixed_height = body_bottom + detail_gap + action_gap + BUTTON_HEIGHT + bottom;
        if detail > 0 && available_pixels > 0 && px(fixed_height + detail) > available_pixels {
            // 한 픽셀 더 차지하기 직전까지가 화면에 들어가는 최대 높이
            let max_height = logical_px_covering(available_pixels + 1) - 1;
            detail = (max_height - fixed_height).max(2 * DETAIL_INSET + 1);
        }
        let action_top = body_bottom + detail_gap + detail + action_gap;
        Self {
            client: (width, fixed_height + detail),
            summary: body(top, summary),
            explanation: body(explanation_top, explanation),
            detail: body(body_bottom + detail_gap, detail),
            actions: body(action_top, BUTTON_HEIGHT),
        }
    }
}
