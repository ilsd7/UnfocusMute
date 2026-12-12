use super::checkbox;
use super::choice_combo::{ChoiceCombo, ChoiceComboIds};
use super::constants::{
    ID_LANGUAGE_PROMPT_COMBO, ID_LANGUAGE_PROMPT_COMBO_FRAME, ID_LANGUAGE_PROMPT_HIDE_ON_CLOSE,
    ID_LANGUAGE_PROMPT_OK, ID_LANGUAGE_PROMPT_START_MINIMIZED, ID_LANGUAGE_PROMPT_STARTUP,
    ID_LANGUAGE_PROMPT_THEME,
};
use super::dialog::{
    Command, Dialog, DialogClass, DialogCommand, DialogIcons, run_dialog, window_size,
};
use super::geometry::edges;
use super::preferences::{
    BehaviorChecks, CHECK_HEIGHT, COMBO_HEIGHT, PreferenceForm, PreferenceFormSpec,
};
#[cfg(test)]
use super::preferences::{THEME_BUTTON_SIZE, centered_top};
use super::theme::{px, resolve_theme, set_active_theme};
use super::win32::ControlParent;
use super::win32::{TextMeasure, WindowResources, move_logical, set_text};
use super::window_position::{
    DialogScale, clamp_window_position_to_rect, primary_work_area_rect, work_area_rect,
};
use crate::config::{PreferenceUpdate, Preferences, ThemePreference, WindowPosition};
use crate::i18n::Language;
use crate::windows_app::error::Result;
use std::{cell::RefCell, ops::ControlFlow};
use windows::Win32::Foundation::{HWND, LRESULT, RECT};
use windows::Win32::Graphics::Gdi::HDC;
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, SWP_NOOWNERZORDER};

struct LanguagePrompt<'a> {
    class_name: &'a [u16],
    form: PreferenceForm,
    start_button: HWND,
    outcome: ControlFlow<Option<Preferences>>,
}

const CLIENT_WIDTH: i32 = 428;
const MIN_CLIENT_HEIGHT: i32 = 213;
const MARGIN: i32 = 24;
const BOTTOM_MARGIN: i32 = 16;
const CONTENT_WIDTH: i32 = CLIENT_WIDTH - MARGIN * 2;
const HEADER: (i32, i32) = (20, COMBO_HEIGHT);
const DIVIDER_Y: i32 = HEADER.0 + HEADER.1 + 11;
const OPTIONS_Y: i32 = DIVIDER_Y + 10;
const OPTION_TALL_HEIGHT: i32 = 44;
const OPTION_TEXT_PADDING: i32 = 28;
const OPTION_GAP: i32 = 4;
const BUTTON_TOP_GAP: i32 = 12;
const BUTTON_HEIGHT: i32 = 34;
const FORM: PreferenceFormSpec = PreferenceFormSpec {
    surface: checkbox::HostSurface::Page,
    columns: (MARGIN, CLIENT_WIDTH - MARGIN),
    language_row: HEADER,
    theme_row: HEADER,
    first_check_y: OPTIONS_Y,
    check_step: CHECK_HEIGHT + OPTION_GAP,
    combo_ids: ChoiceComboIds {
        frame: ID_LANGUAGE_PROMPT_COMBO_FRAME,
        combo: ID_LANGUAGE_PROMPT_COMBO,
    },
    theme_id: ID_LANGUAGE_PROMPT_THEME,
    check_ids: [
        ID_LANGUAGE_PROMPT_START_MINIMIZED,
        ID_LANGUAGE_PROMPT_STARTUP,
        ID_LANGUAGE_PROMPT_HIDE_ON_CLOSE,
    ],
};
const _: () = assert!(prompt_layout([CHECK_HEIGHT; 3]).1 == MIN_CLIENT_HEIGHT);

fn recommended_initial_preferences(language: Language, theme: ThemePreference) -> Preferences {
    Preferences {
        language,
        theme,
        start_minimized: true,
        launch_on_startup: true,
        hide_to_tray_on_close: true,
    }
}

impl<'a> LanguagePrompt<'a> {
    fn new(class_name: &'a [u16], current: Language, theme_preference: ThemePreference) -> Self {
        Self {
            class_name,
            form: PreferenceForm::new(
                recommended_initial_preferences(current, theme_preference),
                &FORM,
            ),
            start_button: HWND::default(),
            outcome: ControlFlow::Continue(()),
        }
    }

    fn refresh_prompt_text(&self, hwnd: HWND) {
        let strings = self.form.values.language.strings();
        set_text(hwnd, strings.first_run_window_title());
        set_text(self.start_button, strings.first_run_start());
        self.layout_controls(hwnd, strings);
    }

    fn layout_controls(&self, hwnd: HWND, strings: &crate::i18n::Strings) {
        let measure = TextMeasure::new(hwnd, self.form.body_font.handle());
        let option_heights =
            BehaviorChecks::labels(strings).map(|text| option_height(measure.width(text)));
        let start_width = (measure.width(strings.first_run_start()) + 44).clamp(96, 180);
        drop(measure);
        let (option_rows, client_height) = prompt_layout(option_heights);
        for (control, bounds) in self.form.checks.handles.into_iter().zip(option_rows) {
            let _ = move_logical(control, bounds, true);
        }
        let start_x = CLIENT_WIDTH - MARGIN - start_width;
        let start_y = client_height - BUTTON_HEIGHT - BOTTOM_MARGIN;
        let _ = move_logical(
            self.start_button,
            [start_x, start_y, start_width, BUTTON_HEIGHT],
            true,
        );
        self.resize_to_client_height(hwnd, client_height);
    }

    fn resize_to_client_height(&self, hwnd: HWND, client_height: i32) {
        let client_height = client_height.max(MIN_CLIENT_HEIGHT);
        let (width, height) = window_size((CLIENT_WIDTH, client_height));
        let Some(current) = super::win32::window_rect(hwnd) else {
            return;
        };
        let position = resized_prompt_position(
            current,
            width,
            height,
            work_area_rect(hwnd),
            self.form.combo.as_ref().is_some_and(ChoiceCombo::dropped),
        );
        let bounds = [position.x, position.y, width, height];
        if super::geometry::pixel_bounds(current) != bounds {
            let _ = super::geometry::position_pixels(hwnd, bounds, None, SWP_NOOWNERZORDER);
        }
    }
}

fn option_height(text_width: i32) -> i32 {
    if text_width + OPTION_TEXT_PADDING > CONTENT_WIDTH {
        OPTION_TALL_HEIGHT
    } else {
        CHECK_HEIGHT
    }
}

fn resized_prompt_position(
    current: RECT,
    width: i32,
    height: i32,
    area: RECT,
    combo_open: bool,
) -> WindowPosition {
    let x = current.left + (current.right - current.left - width) / 2;
    let y = if combo_open {
        current.top
    } else {
        current.top + (current.bottom - current.top - height) / 2
    };
    clamp_window_position_to_rect(WindowPosition { x, y }, width, height, area)
}

const fn prompt_layout([first, second, third]: [i32; 3]) -> ([[i32; 4]; 3], i32) {
    let second_top = OPTIONS_Y + first + OPTION_GAP;
    let third_top = second_top + second + OPTION_GAP;
    let client_height = third_top + third + BUTTON_TOP_GAP + BUTTON_HEIGHT + BOTTOM_MARGIN;
    let rows = [
        [MARGIN, OPTIONS_Y, CONTENT_WIDTH, first],
        [MARGIN, second_top, CONTENT_WIDTH, second],
        [MARGIN, third_top, CONTENT_WIDTH, third],
    ];
    (rows, client_height)
}

pub(super) unsafe fn prompt_initial_language(
    class_name: &[u16],
    resources: WindowResources,
    current: Language,
    theme_preference: ThemePreference,
) -> Result<Option<Preferences>> {
    let scale = DialogScale::current();
    // 언어를 바꿔 세 옵션이 모두 두 줄이 되어도 시작 버튼이 작업 영역 안에 남아야 함
    scale.fit(
        (CLIENT_WIDTH, prompt_layout([OPTION_TALL_HEIGHT; 3]).1),
        primary_work_area_rect(),
    );
    let state = RefCell::new(LanguagePrompt::new(class_name, current, theme_preference));
    let client = (CLIENT_WIDTH, MIN_CLIENT_HEIGHT);
    run_dialog(
        &state,
        None,
        resources,
        current.strings().first_run_window_title(),
        client,
        &mut |_| state.borrow().outcome.is_break(),
    )?;

    let selected = state.borrow().outcome.break_value().flatten();
    if selected.is_none() {
        set_active_theme(resolve_theme(theme_preference));
    }
    Ok(selected)
}

impl Dialog for LanguagePrompt<'_> {
    fn class(&self) -> DialogClass {
        DialogClass {
            name: windows::core::PCWSTR(self.class_name.as_ptr()),
            cursor_error: "load language prompt cursor",
            create_error: "create language prompt",
            default_button: Some(ID_LANGUAGE_PROMPT_OK),
            icons: DialogIcons::BeforeControls,
            checkboxes: Some(FORM.surface),
        }
    }
    unsafe fn create_controls(&mut self, controls: ControlParent) -> Result<()> {
        let hwnd = controls.hwnd;
        let strings = self.form.values.language.strings();

        self.form.create_controls(controls)?;
        self.start_button = controls.button(
            ID_LANGUAGE_PROMPT_OK,
            strings.first_run_start(),
            [490, 282, 96, 34],
        )?;
        self.form.finish_controls(hwnd, [self.start_button]);
        self.layout_controls(hwnd, strings);

        Ok(())
    }
    fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let theme = &self.form.theme;
        self.form.draw(draw).or_else(|| {
            Some(
                draw.CtlID == ID_LANGUAGE_PROMPT_OK as u32
                    && super::win32::draw_flat_button(
                        draw,
                        self.form.body_font.handle(),
                        &theme.palette,
                    ),
            )
        })
    }

    fn command(&mut self, hwnd: HWND, command: Command) -> DialogCommand {
        match command.id {
            id if id == IDCANCEL.0 => {
                if self.outcome.is_continue() {
                    self.outcome = ControlFlow::Break(None);
                }
            }
            ID_LANGUAGE_PROMPT_OK => self.outcome = ControlFlow::Break(Some(self.form.selected())),
            _ => {
                if matches!(
                    self.form.command(hwnd, command),
                    Some(PreferenceUpdate::Language(_))
                ) {
                    self.refresh_prompt_text(hwnd);
                }
            }
        }
        DialogCommand::Handled
    }

    fn theme_changed(&mut self, hwnd: HWND) {
        self.form.refresh_system_theme(hwnd);
    }

    fn erase(&mut self, hwnd: HWND, dc: HDC) -> bool {
        super::memory_bitmap::paint_client(hwnd, dc, |dc, client| {
            super::shapes::fill(dc, &client, self.form.theme.palette.page);
            let divider = edges(
                px(MARGIN),
                px(DIVIDER_Y),
                client.right - px(MARGIN),
                px(DIVIDER_Y) + px(1).max(1),
            );
            super::shapes::fill(dc, &divider, self.form.theme.palette.border);
        })
    }

    fn control_color(&self, dc: HDC, _child: HWND, is_edit: bool) -> Option<LRESULT> {
        let theme = &self.form.theme;
        (!is_edit)
            .then(|| super::win32::static_label_color(dc, theme.palette.text, theme.palette.page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_and_theme_controls_share_vertical_center() {
        assert_eq!(
            centered_top(FORM.language_row, COMBO_HEIGHT) * 2 + COMBO_HEIGHT,
            centered_top(FORM.theme_row, THEME_BUTTON_SIZE) * 2 + THEME_BUTTON_SIZE
        );
    }

    #[test]
    fn recommended_initial_preferences_enable_every_option() {
        let preferences = recommended_initial_preferences(Language::En, ThemePreference::System);

        assert_eq!(preferences.language, Language::En);
        assert_eq!(preferences.theme, ThemePreference::System);
        assert!(preferences.start_minimized);
        assert!(preferences.launch_on_startup);
        assert!(preferences.hide_to_tray_on_close);
    }

    #[test]
    fn startup_tray_notice_names_the_localized_quit_command() {
        for language in Language::ALL {
            let strings = language.strings();
            assert!(
                strings
                    .first_run_startup_tray_notice()
                    .contains(strings.quit()),
                "{language:?}"
            );
        }
    }

    #[test]
    fn prompt_height_grows_with_wrapped_options() {
        assert_eq!(option_height(200), CHECK_HEIGHT);
        assert_eq!(option_height(CONTENT_WIDTH), OPTION_TALL_HEIGHT);
        assert_eq!(prompt_layout([CHECK_HEIGHT; 3]).1, MIN_CLIENT_HEIGHT);
        assert_eq!(
            prompt_layout([OPTION_TALL_HEIGHT, CHECK_HEIGHT, CHECK_HEIGHT]).1,
            MIN_CLIENT_HEIGHT + OPTION_TALL_HEIGHT - CHECK_HEIGHT
        );
    }

    #[test]
    fn switching_language_near_work_area_bottom_keeps_the_start_button_visible() {
        let area = edges(-800, 0, 0, 600);
        let current = edges(-700, 300, -150, 570);
        for open in [true, false] {
            let position = resized_prompt_position(current, 550, 360, area, open);
            assert_eq!((position.x, position.y), (-700, 240));
        }
        assert_eq!(
            resized_prompt_position(current, 550, 290, area, true).y,
            current.top
        );
    }
}
