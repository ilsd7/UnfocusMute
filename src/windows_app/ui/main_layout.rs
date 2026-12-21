mod controls;
use super::prelude::*;
pub(super) use controls::HeaderControls;

use super::geometry::{inset, move_pixels, scale_edges};
use super::search_picker::SEARCH_PICKER_HEIGHT;
use super::theme::{ResolvedTheme, apply_native_control_theme, resolve_theme};
use super::win32::{measure_padded_text_width_px, move_logical, set_text};
use super::window_position::update_user_scale_from_window;
use super::{AppWindow, theme};
use crate::i18n::APP_TITLE;

const HEADER_PADDING: i32 = 9;
const HEADER_ROW: RECT = edges(
    14,
    HEADER_PADDING,
    WINDOW_WIDTH - 30,
    HEADER_PADDING + ICON_BUTTON_SIZE,
);
const HEADER_ITEM_GAP: i32 = 14;
const TOOLBAR_GAP: i32 = 8;
const PID_GAP: i32 = 6;
const SECTION_GAP: i32 = 10;
pub(super) const TARGET_TEXT_INSET: i32 = 14;
pub(super) const TARGET_LIST_INSET: i32 = 4;
const SEARCH_TOOLBAR: RECT = {
    let top = HEADER_ROW.bottom + HEADER_PADDING;
    RECT {
        top,
        bottom: top + SEARCH_PICKER_HEIGHT + SECTION_GAP,
        ..HEADER_ROW
    }
};
pub(super) const TARGET_PANEL: RECT = RECT {
    top: SEARCH_TOOLBAR.bottom,
    bottom: WINDOW_HEIGHT - 56,
    ..SEARCH_TOOLBAR
};
pub(super) const HEADER_STATUS_HORIZONTAL_PADDING: i32 = 1;
pub(super) const HEADER_TEXT_OFFSET: i32 = ICON_BUTTON_SIZE / 2 + 12;
const EMPTY_TITLE_BOUNDS: [i32; 4] = {
    let title_column = inset(TARGET_PANEL, TARGET_TEXT_INSET, 0);
    let (width, _) = rect_size(title_column);
    let center = (TARGET_PANEL.top + TARGET_PANEL.bottom) / 2;
    [title_column.left, center - 12, width, 24]
};

fn position_target_list(list: HWND) {
    move_pixels(
        list,
        inset(scale_edges(TARGET_PANEL, px), px(TARGET_LIST_INSET), px(6)),
        false,
    );
}

struct SearchToolbarLayout {
    search: [i32; 4],
    add: [i32; 4],
    scope: [i32; 4],
    pid: [i32; 4],
    help: [i32; 4],
}

impl AppWindow {
    pub(super) fn rescale_ui_to_window(&mut self) {
        if self.header.status == HWND::default() || unsafe { IsIconic(self.hwnd).as_bool() } {
            return;
        }
        let scale_changed = update_user_scale_from_window(self.hwnd);
        let scale = theme::user_ui_scale();
        // 창을 끌기만 해도 WM_EXITSIZEMOVE가 옴. 이때 콤보 크기를 다시 잡으면 입력란이 잠깐 목록 높이로 늘어남
        let settle = !self.interactive_resize && self.settled_ui_scale != scale;
        if !scale_changed && !settle {
            return;
        }

        let fonts_changed = settle && !self.fonts.match_scale();
        if fonts_changed {
            // 마지막 컨트롤까지 새 글꼴을 받기 전에는 이전 글꼴도 사용 중
            let previous = std::mem::replace(&mut self.fonts, theme::Fonts::new());
            self.apply_scaled_fonts();
            drop(previous);
        }
        let previous_status_width = self.target_list.status_width;
        if settle {
            self.refresh_target_status_width();
            self.settled_ui_scale = scale;
            if !self.target_list.rows.is_empty() {
                let _ = win32::post(self.hwnd, WM_REFRESH_TARGET_APPS);
            }
        }
        if scale_changed || fonts_changed {
            self.layout_scaled_controls();
            self.target_list
                .sync_heights(0..self.target_list.rows.len());
            win32::redraw_children(self.hwnd, None);
        } else if previous_status_width != self.target_list.status_width {
            self.target_list.redraw();
        }
    }

    fn layout_scaled_controls(&self) {
        let issue_visible = self.issues.visible().is_some();
        self.layout_header(issue_visible);
        position_target_list(self.target_list.hwnd);
        win32::move_logical(self.target_list.empty_title, EMPTY_TITLE_BOUNDS, false);
        self.layout_search_toolbar();
    }

    pub(super) fn refresh_text(&mut self) {
        let strings = self.config.language.strings();
        let language_changed = !std::ptr::eq(self.strings, strings);
        self.strings = strings;
        self.refresh_target_status_width();
        set_text(self.hwnd, APP_TITLE);
        self.localize_controls();
        self.refresh_target_list();
        if language_changed {
            self.layout_search_toolbar();
        }
        self.status.last = None;
        self.update_status();
        win32::redraw_children(self.hwnd, None);
    }

    pub(super) fn localize_controls(&mut self) {
        let strings = self.strings;
        win32::set_rtl_reading(self.target_list.empty_title, self.config.language.is_rtl());
        set_text(self.target_list.empty_title, strings.empty_target_list());
        if let Some(scope) = &mut self.search.scope {
            scope.set_accessible_name(strings.search_scope());
            scope.set_items(strings.process_sources(), self.search.source as usize);
        }
        for (control, label) in [
            (self.search.pid_help, strings.pid_details_help_title()),
            (self.header.settings_button, strings.settings_title()),
            (self.search.register_button, strings.add_selected()),
        ] {
            set_text(control, label);
        }
        win32::set_accessible_name(self.target_list.hwnd, strings.registered_apps());
        if let Some(picker) = &self.search.picker {
            picker.localize_results(strings);
        }
        self.localize_process_search();
    }

    pub(super) fn refresh_system_theme(&mut self) {
        self.apply_resolved_theme(resolve_theme(self.config.theme));
    }

    pub(super) fn apply_resolved_theme(&mut self, resolved: ResolvedTheme) {
        if !self.theme.refresh_window(self.hwnd, resolved) {
            return;
        }
        apply_native_control_theme(self.target_list.hwnd);
        apply_native_control_theme(self.search.pid_toggle);
        if let Some(combo) = &self.search.scope {
            combo.apply_native_theme();
        }
        if let Some(process_picker) = &self.search.picker {
            process_picker.apply_native_theme();
        }
        // 자식 창을 바로 그리면 WM_DRAWITEM이 다시 들어오므로 현재 메시지 처리가 끝난 뒤 갱신
        let _ = win32::post(self.hwnd, WM_REFRESH_THEME_VISUALS);
    }

    fn refresh_target_status_width(&mut self) {
        let measure = TextMeasure::new(self.hwnd, self.fonts.body.handle());
        self.target_list.status_width = measure
            .width(self.strings.target_ready())
            .max(measure.width(self.strings.target_muted()))
            .max(measure.width(self.strings.target_excluded()))
            .saturating_add(8)
            .max(58);
    }

    fn search_toolbar(&self) -> SearchToolbarLayout {
        let measure = TextMeasure::new(self.hwnd, self.fonts.body.handle());
        let add_width = (measure.width(self.strings.add_selected()) + 34).clamp(76, 150);
        let label = self.strings.process_sources()[self.search.source as usize];
        let scope_width = Surface::Toolbar.field_width(measure.width(label));
        let pid_width = measure.width(PID_LABEL) + 24;
        let help_width = if self.search.by_pid { 20 } else { 0 };
        let pid_x = SEARCH_TOOLBAR.right - help_width - pid_width;
        let scope_x = pid_x - PID_GAP - scope_width;
        let add_x = scope_x - TOOLBAR_GAP - add_width;
        let bounds = |x, width| [x, SEARCH_TOOLBAR.top, width, SEARCH_PICKER_HEIGHT];
        SearchToolbarLayout {
            search: bounds(
                SEARCH_TOOLBAR.left,
                add_x - TOOLBAR_GAP - SEARCH_TOOLBAR.left,
            ),
            add: bounds(add_x, add_width),
            scope: bounds(scope_x, scope_width),
            pid: bounds(pid_x, pid_width),
            help: bounds(pid_x + pid_width, help_width),
        }
    }

    pub(super) fn layout_search_toolbar(&self) {
        let row = self.search_toolbar();
        if let Some(picker) = &self.search.picker {
            picker.layout(row.search);
        }
        if let Some(scope) = &self.search.scope {
            scope.layout(row.scope);
        }
        for (control, bounds) in [
            (self.search.register_button, row.add),
            (self.search.pid_toggle, row.pid),
            (self.search.pid_help, row.help),
        ] {
            move_logical(control, bounds, false);
        }
    }

    pub(super) fn redraw_search_toolbar(&self) {
        self.redraw_region(SEARCH_TOOLBAR);
    }

    pub(super) fn layout_header(&self, issue_visible: bool) {
        let width =
            measure_padded_text_width_px(self.hwnd, self.fonts.list.handle(), self.status.header);
        let layout = fit_header_row(width, issue_visible, px);
        for (control, bounds) in [
            (self.header.status, layout.status),
            (self.header.issue_message, layout.issue),
            (self.header.settings_button, layout.settings),
        ] {
            move_pixels(control, bounds, false);
        }
        let message = self.header.issue_message;
        if !issue_visible && !message.is_invalid() && unsafe { GetFocus() } == message {
            win32::focus(self.header.status);
        }
        win32::show_control(message, issue_visible);
    }

    pub(super) fn redraw_header(&self) {
        self.redraw_region(HEADER_ROW);
    }

    fn redraw_region(&self, rect: RECT) {
        win32::redraw_children(self.hwnd, Some(&scale_edges(rect, px)));
    }

    fn apply_scaled_fonts(&mut self) {
        let font = self.fonts.body.handle();
        self.apply_font_to_controls(font, false);
        if let Some(combo) = &self.search.scope {
            combo.set_font(font, false);
        }
        if let Some(process_picker) = &self.search.picker {
            process_picker.set_fonts(font, self.fonts.list.handle(), false);
        }
    }

    fn apply_font_to_controls(&self, font: HGDIOBJ, redraw: bool) {
        let header = &self.header;
        for hwnd in [
            header.status,
            header.issue_message,
            self.target_list.hwnd,
            self.target_list.empty_title,
            self.search.pid_toggle,
            self.search.pid_help,
            self.search.register_button,
            header.settings_button,
        ] {
            if !hwnd.is_invalid() {
                win32::set_font(hwnd, font, redraw);
            }
        }
    }
}

struct HeaderRowLayout {
    status: RECT,
    issue: RECT,
    settings: RECT,
}

fn fit_header_row(text_width: i32, has_issue: bool, scale: impl Fn(i32) -> i32) -> HeaderRowLayout {
    // 그릴 때와 같은 픽셀 단위로 여백을 더해야 소수 배율에서 글자 폭이 줄지 않음
    let row = scale_edges(HEADER_ROW, &scale);
    let settings_x = row.right - rect_size(row).1;
    let text_x = row.left + scale(HEADER_TEXT_OFFSET);
    let available = (settings_x - scale(HEADER_ITEM_GAP) - text_x).max(1);
    let issue_x = text_x - scale(HEADER_STATUS_HORIZONTAL_PADDING);
    let text_end = text_x
        + text_width
            .saturating_add(scale(HEADER_STATUS_HORIZONTAL_PADDING))
            .clamp(1, available);
    let bounds = |x, end| edges(x, row.top, end, row.bottom);
    HeaderRowLayout {
        status: bounds(row.left, if has_issue { issue_x } else { text_end }),
        issue: bounds(issue_x, text_end),
        settings: bounds(settings_x, row.right),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toolbar_pairs_search_with_register_and_keeps_pid_on_the_right() {
        use super::super::ProcessSource;
        use crate::i18n::Language;

        let window = win32::TestWindow::hidden([0; 4]);
        let mut app = AppWindow::for_test(Default::default(), Some(HWND::default()));
        app.hwnd = window.controls.hwnd;
        let original = theme::user_ui_scale();
        for scale in [1000, 1040, 1125, 1208, 1250, 1500, 1750, 2000, 3000] {
            theme::set_user_ui_scale(scale);
            app.fonts = theme::Fonts::new();
            let measure = TextMeasure::new(app.hwnd, app.fonts.body.handle());
            for lang in Language::ALL {
                app.strings = lang.strings();
                for (by_pid, cue) in [
                    (false, app.strings.process_search_placeholder()),
                    (true, app.strings.pid_search_placeholder()),
                ] {
                    app.search.by_pid = by_pid;
                    let [audio, all] = [ProcessSource::AudioSessions, ProcessSource::AllProcesses]
                        .map(|source| {
                            app.search.source = source;
                            app.search_toolbar()
                        });
                    assert!(audio.search[2] >= measure.width(app.strings.no_audio_apps()) + 41);
                    assert_eq!(audio.pid, all.pid);
                    assert_eq!(audio.help, all.help);
                    assert_eq!(audio.add[2], all.add[2]);
                    for (row, label) in [audio, all].iter().zip(app.strings.process_sources()) {
                        let [x, _, width, _] = row.scope;
                        let text =
                            Surface::Toolbar.choice_text_rect(edges(px(x), 0, px(x + width), 0));
                        assert!(
                            text.right - text.left > px(measure.width(label)),
                            "{lang:?}, {scale}, {label}"
                        );
                        assert!(row.add[2] >= measure.width(app.strings.add_selected()) + 16);
                        assert!(
                            row.search[2] >= measure.width(cue) + 41,
                            "{lang:?}, {scale}, {by_pid}, {label}"
                        );
                        let mut end = TARGET_PANEL.left;
                        for ([x, y, width, height], gap) in [
                            (row.search, 0),
                            (row.add, TOOLBAR_GAP),
                            (row.scope, TOOLBAR_GAP),
                            (row.pid, PID_GAP),
                            (row.help, 0),
                        ] {
                            assert_eq!(x, end + gap);
                            assert_eq!((y, height), (SEARCH_TOOLBAR.top, SEARCH_PICKER_HEIGHT));
                            end = x + width;
                        }
                        assert_eq!(end, TARGET_PANEL.right);
                    }
                }
            }
        }
        theme::set_user_ui_scale(original);
    }

    #[test]
    fn header_preserves_measured_text_width_up_to_the_settings_button() {
        for milli in [750, 1000, 1125, 1250, 1667, 2000] {
            let scale = |n| (n * milli + 500) / 1000;
            let start = scale(HEADER_ROW.left) + scale(HEADER_TEXT_OFFSET);
            let pad = scale(HEADER_STATUS_HORIZONTAL_PADDING);
            for text_width in [0, 74, 111] {
                let normal = fit_header_row(text_width, false, scale);
                let error = fit_header_row(text_width, true, scale);
                let above = normal.status.top;
                let below = scale(SEARCH_TOOLBAR.top) - normal.status.bottom;
                assert!(above.abs_diff(below) <= 1);
                assert!((normal.status.bottom - above).abs_diff(scale(28)) <= 1);
                for button in [normal.settings, error.status, error.issue] {
                    assert_eq!((button.top, button.bottom), (above, normal.status.bottom));
                }
                assert_eq!(error.status.right, error.issue.left);
                assert_eq!(error.issue.left + pad, start);
                assert_eq!(rect_size(error.issue).0, text_width + 2 * pad);
                assert_eq!(error.issue.right, normal.status.right);
                assert_eq!(normal.settings, error.settings);
                let (width, height) = rect_size(normal.settings);
                assert_eq!(width, height);
                assert_eq!(normal.status.left, scale(TARGET_PANEL.left));
                assert_eq!(normal.settings.right, scale(TARGET_PANEL.right));
            }
            let long = fit_header_row(i32::MAX, true, scale);
            assert_eq!(
                long.issue.right + scale(HEADER_ITEM_GAP),
                long.settings.left
            );
        }
    }
}
