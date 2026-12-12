mod layout;

use super::constants::{
    ID_ISSUE_DIALOG_COPY, ID_ISSUE_DIALOG_DETAIL, ID_ISSUE_DIALOG_IGNORE, INFO_DIALOG_CLASS_NAME,
    ISSUE_DIALOG_CLASS_NAME, SS_NOPREFIX_STYLE, SS_OWNERDRAW_STYLE,
};
use super::dialog::{
    Command, Dialog, DialogButtons, DialogClass, DialogCommand, DialogIcons, DialogSurface,
    run_dialog,
};
use super::drawing::TextPainter;
use super::geometry::place_after;
use super::theme::{
    UI_FONT_POINTS, UiFont, apply_native_control_theme, px, resolve_theme, set_active_theme,
};
use super::win32::{
    ControlParent, WindowResources, rtl_text_format, set_rtl_reading, themed_control_color,
    window_frame_size,
};
use crate::config::ThemePreference;
use crate::i18n::Language;
use crate::windows_app::error::{Context, Result};
use crate::windows_app::error_message_box;
use layout::{DETAIL_INSET, MessageKind, MessageLayout};
use std::{borrow::Cow, cell::RefCell};
use windows::Win32::Foundation::{HWND, LRESULT};
use windows::Win32::Graphics::Gdi::{DT_NOCLIP, DT_NOPREFIX, DT_WORDBREAK, HDC};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, EM_SETSEL, ODT_STATIC};
use windows::Win32::UI::WindowsAndMessaging::{IDCANCEL, WINDOW_STYLE, WM_COPY, WS_VSCROLL};

const EDIT_STYLE: WINDOW_STYLE = WINDOW_STYLE(0x0004 | 0x0040 | 0x0800);
const DIAGNOSTIC_APP_VERSION: &str = concat!("UnfocusMute v", env!("CARGO_PKG_VERSION"));

pub(super) struct IssueDialogContent<'a> {
    pub(super) title: &'a str,
    pub(super) summary: &'a str,
    pub(super) explanation: Option<&'a str>,
    pub(super) detail: Option<Cow<'a, str>>,
    pub(super) diagnostic_code: Option<&'static str>,
    pub(super) allow_ignore: bool,
}

impl IssueDialogContent<'_> {
    fn explanation(&self) -> Option<&str> {
        self.explanation.filter(|text| !text.trim().is_empty())
    }

    fn diagnostic(&self) -> Option<String> {
        self.diagnostic_code
            .map(|code| diagnostic_detail_text(code, self.detail.as_deref()))
    }

    pub(super) fn fallback_body(&self) -> String {
        let diagnostic = self.diagnostic();
        let mut body = self.summary.to_owned();
        for text in [self.explanation(), diagnostic.as_deref()]
            .into_iter()
            .flatten()
        {
            body.push_str("\n\n");
            body.push_str(text);
        }
        body
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum IssueDialogResult {
    Acknowledged,
    Dismissed,
    Ignored,
}

struct MessageDialog<'a> {
    kind: MessageKind,
    content: &'a IssueDialogContent<'a>,
    language: Language,
    detail: Option<String>,
    layout: MessageLayout,
    buttons: DialogButtons,
    result: Option<IssueDialogResult>,
    summary: HWND,
    surface: DialogSurface,
}

#[derive(Clone, Copy)]
pub(super) struct DialogOwner {
    pub(super) hwnd: HWND,
    pub(super) resources: WindowResources,
    pub(super) language: Language,
    pub(super) theme: ThemePreference,
}

impl DialogOwner {
    pub(super) fn info(self, title: &str, body: &str) -> Result<()> {
        let content = IssueDialogContent {
            title,
            summary: body,
            explanation: None,
            detail: None,
            diagnostic_code: None,
            allow_ignore: false,
        };
        self.show(MessageKind::Info, &content).map(|_| ())
    }

    fn show(self, kind: MessageKind, content: &IssueDialogContent) -> Result<IssueDialogResult> {
        let Self {
            hwnd: parent,
            resources,
            language,
            theme: preference,
        } = self;
        set_active_theme(resolve_theme(preference));
        let detail = content.diagnostic();
        let owner = (!parent.is_invalid()).then_some(parent);
        let area = owner.map_or_else(
            super::window_position::primary_work_area_rect,
            super::window_position::work_area_rect,
        );
        let scale = owner
            .is_none()
            .then(super::window_position::DialogScale::current);
        let available_pixels = if detail.is_some() {
            let (_, frame_height) = window_frame_size(super::dialog::STYLE);
            area.bottom
                .saturating_sub(area.top)
                .saturating_sub(frame_height)
        } else {
            0
        };
        let (font, layout, buttons) = loop {
            let font = UiFont::new(UI_FONT_POINTS);
            let (layout, buttons) = MessageLayout::measure(
                parent,
                &font,
                language,
                kind,
                content,
                detail.as_deref(),
                available_pixels,
            );
            if !scale
                .as_ref()
                .is_some_and(|scale| scale.fit(layout.client, area))
            {
                break (font, layout, buttons);
            }
        };
        let client = layout.client;
        let state = RefCell::new(MessageDialog {
            kind,
            content,
            language,
            detail,
            layout,
            buttons,
            surface: DialogSurface::new(preference, font),
            result: None,
            summary: HWND::default(),
        });
        run_dialog(&state, owner, resources, content.title, client, &mut |_| {
            state.borrow().result.is_some()
        })?;
        Ok(state
            .borrow()
            .result
            .unwrap_or(IssueDialogResult::Dismissed))
    }

    pub(super) fn report(self, content: &IssueDialogContent) -> IssueDialogResult {
        self.show(MessageKind::Issue, content).unwrap_or_else(|_| {
            error_message_box(Some(self.hwnd), content.title, &content.fallback_body());
            IssueDialogResult::Acknowledged
        })
    }
}

impl Dialog for MessageDialog<'_> {
    fn class(&self) -> DialogClass {
        match self.kind {
            MessageKind::Info => DialogClass {
                name: INFO_DIALOG_CLASS_NAME,
                cursor_error: "load info dialog cursor",
                create_error: "create info dialog",
                icons: DialogIcons::ClassOnly,
                default_button: Some(self.kind.ok_id()),
                checkboxes: None,
            },
            MessageKind::Issue => DialogClass {
                name: ISSUE_DIALOG_CLASS_NAME,
                cursor_error: "load issue dialog cursor",
                create_error: "create issue dialog",
                icons: DialogIcons::AfterControls,
                default_button: Some(self.kind.ok_id()),
                checkboxes: None,
            },
        }
    }

    unsafe fn create_controls(&mut self, controls: ControlParent) -> Result<()> {
        let layout = &self.layout;
        let font = self.surface.font.handle();
        // 힌디어처럼 양쪽으로 획이 뻗는 글꼴도 줄바꿈 위치는 유지하고 그릴 영역만 넓힘
        let label = |text, [x, y, w, h]: [i32; 4]| {
            let label = controls.label(
                text,
                SS_OWNERDRAW_STYLE | SS_NOPREFIX_STYLE,
                [x - 1, y, w + 2, h],
            )?;
            set_rtl_reading(label, self.language.is_rtl());
            super::win32::set_font(label, font, true);
            Ok::<_, crate::windows_app::error::AppError>(label)
        };
        self.summary = label(self.content.summary, layout.summary)?;
        if let Some(text) = self.content.explanation() {
            label(text, layout.explanation)?;
        }
        if let Some(text) = self.detail.as_deref() {
            let edit = self.surface.create_edit(
                controls,
                ID_ISSUE_DIALOG_DETAIL,
                text,
                WS_VSCROLL | EDIT_STYLE,
                layout.detail,
                DETAIL_INSET,
            )?;
            apply_native_control_theme(edit);
            place_after(self.surface.frame, edit)
                .context("place issue detail frame behind edit")?;
            for item in [self.surface.frame, edit] {
                super::win32::set_font(item, font, true);
            }
        }
        let [_, _, ok] = self.buttons.create(controls, font, layout.actions)?;
        super::win32::focus(if self.surface.edit.is_invalid() {
            ok
        } else {
            self.surface.edit
        });
        Ok(())
    }

    fn draw(&self, draw: &DRAWITEMSTRUCT) -> Option<bool> {
        let id = draw.CtlID as i32;
        if self.kind == MessageKind::Issue && draw.hwndItem == self.surface.frame {
            Some(self.surface.draw_edit_frame(draw))
        } else if draw.CtlType == ODT_STATIC {
            let colors = &self.surface.theme.palette;
            let summary = draw.hwndItem == self.summary;
            let (text, [x, _, width, _]) = if summary {
                (self.content.summary, self.layout.summary)
            } else {
                (self.content.explanation()?, self.layout.explanation)
            };
            let color = if summary && self.kind == MessageKind::Issue {
                colors.status_muted
            } else {
                colors.text
            };
            let mut bounds = draw.rcItem;
            bounds.left += px(x) - px(x - 1);
            bounds.right = bounds.left + px(x + width) - px(x);
            super::shapes::fill(draw.hDC, &draw.rcItem, colors.page);
            TextPainter::new(draw.hDC, self.surface.font.handle()).text(
                text,
                bounds,
                color,
                DT_WORDBREAK | DT_NOPREFIX | DT_NOCLIP | rtl_text_format(self.language.is_rtl()),
                None,
            );
            Some(true)
        } else {
            (id == self.kind.ok_id()
                || (self.kind == MessageKind::Issue
                    && matches!(id, ID_ISSUE_DIALOG_COPY | ID_ISSUE_DIALOG_IGNORE)))
            .then(|| self.surface.draw_button(draw))
        }
    }

    fn command(&mut self, _hwnd: HWND, command: Command) -> DialogCommand {
        let id = command.id;
        if id == ID_ISSUE_DIALOG_COPY && self.kind == MessageKind::Issue {
            if !self.surface.edit.is_invalid() {
                unsafe {
                    super::win32::send(self.surface.edit, EM_SETSEL, 0, -1);
                    super::win32::send(self.surface.edit, WM_COPY, 0, 0);
                }
            }
        } else {
            self.result = Some(match id {
                id if id == self.kind.ok_id() => IssueDialogResult::Acknowledged,
                id if id == IDCANCEL.0 => IssueDialogResult::Dismissed,
                ID_ISSUE_DIALOG_IGNORE if self.content.allow_ignore => IssueDialogResult::Ignored,
                _ => return DialogCommand::Unhandled,
            });
        }
        DialogCommand::Handled
    }

    fn edit_surface(&mut self) -> Option<&mut DialogSurface> {
        Some(&mut self.surface)
    }

    fn control_color(&self, dc: HDC, child: HWND, _: bool) -> Option<LRESULT> {
        let colors = &self.surface.theme.palette;
        if self.kind == MessageKind::Issue && child == self.surface.edit {
            return themed_control_color(dc, colors.text, colors.input);
        }
        None
    }
}

fn diagnostic_detail_text(code: &str, detail: Option<&str>) -> String {
    let detail = detail
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("unavailable");
    format!("{DIAGNOSTIC_APP_VERSION}\r\nissue={code}\r\ndetail={detail}")
}

#[cfg(test)]
mod tests;
