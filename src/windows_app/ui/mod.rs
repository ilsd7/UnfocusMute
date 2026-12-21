// 창 프로시저와 컨트롤에서 공유하는 Windows 형식, 메시지, 명령 ID
mod prelude {
    pub(super) use super::{
        constants::*,
        drawing::TextPainter,
        geometry::{edges, pixel_center_y_twice, point, rect_size},
        memory_bitmap::dib_pixel,
        theme::{Surface, ThemePalette, UiFont, px},
        win32::{
            self, Command, ControlMessage, ControlParent, DeviceContext, NativeItems,
            SelectedGdiObject, Subclass, TextMeasure, WindowResources,
        },
    };
    pub(super) use crate::windows_app::error::{AppError, Context, Result};
    pub(super) use windows::Win32::{
        Foundation::{
            COLORREF, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM,
        },
        Graphics::Gdi::*,
        UI::{
            Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT},
            Input::KeyboardAndMouse::*,
            Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
            WindowsAndMessaging::*,
        },
    };
    pub(super) use windows::core::{BOOL, Owned, PCWSTR, w};
}

mod app_actions;
mod audio_runtime;
mod bootstrap;
mod checkbox;
mod choice_combo;
mod config_store;
mod config_sync;
mod constants;
mod dialog;
mod drawing;
mod foreground;
mod geometry;
mod language_prompt;
mod lifecycle;
mod main_layout;
mod main_paint;
mod memory_bitmap;
mod message_dialog;
mod modal_window;
mod popup_list;
mod popup_menu;
mod preferences;
mod process_choice;
mod process_search;
mod row_change;
mod runtime_state;
mod search_picker;
mod settings_window;
mod shapes;
mod single_instance;
mod status;
mod target_note_prompt;
mod targets;
mod theme;
mod timers;
mod tray;
mod win32;
mod window_position;
mod window_proc;

use crate::config::AppConfig;
use crate::i18n::Strings;
pub use bootstrap::run;
pub(crate) use bootstrap::show_startup_error;
use process_search::{ProcessSearch, ProcessSource};
use windows::Win32::Foundation::HWND;

use app_actions::Action;
use config_store::{ConfigStore, Reload};
use constants::*;
use main_layout::HeaderControls;
use row_change::RowChange;
use runtime_state::Monitor;
use status::{IssueDialogRequest, IssueState, StatusDisplay};
use targets::TargetList;
use theme::{Fonts, ThemeSurface};
use win32::WindowResources;

struct AppWindow {
    hwnd: HWND,
    header: HeaderControls,
    search: ProcessSearch,
    config: AppConfig,
    config_store: ConfigStore,
    target_list: TargetList,
    strings: &'static Strings,
    runtime: Monitor,
    status: StatusDisplay,
    resources: WindowResources,
    settings_window_open: bool,
    minimized: bool,
    interactive_resize: bool,
    settled_ui_scale: i32,
    tray_added: bool,
    issues: IssueState,
    theme: ThemeSurface,
    fonts: Fonts,
    default_button_id: std::cell::Cell<i32>,
    create_error: Option<String>,
}

impl AppWindow {
    fn new(
        mut config: AppConfig,
        resources: WindowResources,
        initial_issues: IssueState,
        handoff_source: Option<HWND>,
        origin: config_store::LaunchOrigin,
    ) -> Self {
        if handoff_source.is_some() {
            // 등록과 메모는 복구에 사용하고, 음소거 기록은 이전 버전이 종료한 뒤 다시 확인
            config.clear_mute_recovery();
        }
        let strings = config.language.strings();
        let config_store = ConfigStore::new(&config, origin);
        let runtime = Monitor::new(handoff_source, &config);
        Self {
            hwnd: HWND::default(),
            header: HeaderControls::default(),
            search: ProcessSearch::default(),
            target_list: TargetList::default(),
            config_store,
            config,
            strings,
            runtime,
            status: StatusDisplay::default(),
            resources,
            settings_window_open: false,
            minimized: false,
            interactive_resize: false,
            settled_ui_scale: theme::user_ui_scale(),
            tray_added: false,
            issues: initial_issues,
            theme: ThemeSurface::current(),
            fonts: Fonts::new(),
            default_button_id: ID_ADD_SELECTED.into(),
            create_error: None,
        }
    }

    #[cfg(test)]
    fn for_test(config: AppConfig, handoff_source: Option<HWND>) -> Self {
        let instance = crate::windows_app::module_instance().unwrap();
        let resources = unsafe { win32::WindowResources::load(instance) };
        let origin = if handoff_source.is_some() {
            config_store::LaunchOrigin::WaitingForReadableFile
        } else {
            config_store::LaunchOrigin::Confirmed(crate::config::ConfigSourceStamp::Unknown)
        };
        Self::new(
            config,
            resources,
            IssueState::default(),
            handoff_source,
            origin,
        )
    }
}

fn main_window_should_be_shown(start_hidden: bool, tray_added: bool, issues: &IssueState) -> bool {
    !start_hidden || !tray_added || issues.requires_attention()
}
