use super::super::{
    drawing::{SINGLE_LINE, TextPainter},
    memory_bitmap::paint_buffered,
    shapes,
    theme::active_palette,
    win32,
};
use super::{ARROW_SLOT_WIDTH, animation_setting_enabled, cue_fade::CueFade};
use crate::windows_app::ui::{constants::WM_SEARCH_EDIT_BACKGROUND, geometry::edges, theme::px};
use std::cell::{Cell, RefCell};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, ExcludeClipRect, HDC, HGDIOBJ,
};
use windows::Win32::UI::Controls::DRAWITEMSTRUCT;
use windows::Win32::UI::Controls::{EM_GETSEL, EM_SETSEL};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, VIRTUAL_KEY, VK_END, VK_HOME, VK_LEFT, VK_RIGHT,
};
use windows::Win32::UI::Shell::DefSubclassProc;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCaretPos, KillTimer, PRF_CLIENT, SPI_GETCLIENTAREAANIMATION, SetTimer, WM_CHAR,
    WM_ERASEBKGND, WM_GETFONT, WM_IME_ENDCOMPOSITION, WM_IME_STARTCOMPOSITION, WM_KEYDOWN,
    WM_KILLFOCUS, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_PAINT, WM_PRINTCLIENT, WM_SETFOCUS, WM_SETTEXT,
    WM_TIMER,
};

const CUE_FADE_TIMER: usize = 0x554D_0002;

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub(super) enum KeyboardHighlight {
    #[default]
    None,
    Browsing,
    Editing,
}

#[derive(Default)]
pub(super) struct SearchEdit {
    pub(super) hwnd: HWND,
    pub(super) frame: HWND,
    pub(super) placeholder: Cell<(&'static str, Option<&'static str>)>,
    fade: Cell<Option<CueFade>>,
    painting_text: Cell<bool>,
    pub(super) suffix: RefCell<String>,
    pub(super) composing: Cell<bool>,
    pub(super) just_focused: Cell<bool>,
    pub(super) dismissed: Cell<bool>,
    pub(super) keyboard_highlight: Cell<KeyboardHighlight>,
}

impl SearchEdit {
    pub(super) fn set_completion(&self, suffix: &str) {
        if self.suffix.borrow().as_str() != suffix {
            suffix.clone_into(&mut self.suffix.borrow_mut());
            win32::invalidate_control(self.hwnd);
        }
    }

    pub(super) fn set_highlight(&self, next: KeyboardHighlight) -> bool {
        let was_highlighted = self.keyboard_highlight.replace(next) != KeyboardHighlight::None;
        if was_highlighted != (next != KeyboardHighlight::None) && self.has_completion() {
            win32::invalidate_control(self.hwnd);
        }
        was_highlighted
    }

    pub(super) fn has_completion(&self) -> bool {
        !self.dismissed.get() && !self.suffix.borrow().is_empty()
    }

    pub(super) fn has_keyboard_highlight(&self) -> bool {
        self.keyboard_highlight.get() != KeyboardHighlight::None
    }

    pub(super) fn edit_at_caret(&self) {
        self.just_focused.set(false);
        if !self.composing.get() && self.keyboard_highlight.get() == KeyboardHighlight::Browsing {
            // 커서를 옮겨도 Enter나 Tab으로 확정할 후보는 유지하고, Space는 공백 입력에 사용
            self.keyboard_highlight.set(KeyboardHighlight::Editing);
        }
    }

    pub(super) fn draw_frame(&self, draw: &DRAWITEMSTRUCT) -> bool {
        if draw.hwndItem != self.frame {
            return false;
        }

        let palette = active_palette();
        let focused = unsafe { GetFocus() } == self.hwnd;
        let contrast = palette.contrast_row(false, false);
        let border_color = if focused && contrast.is_none() {
            palette.link
        } else {
            palette.border
        };
        win32::draw_input_frame(draw, &palette, border_color);

        let separator_width = px(1).max(1);
        let separator_x = draw.rcItem.right.saturating_sub(px(ARROW_SLOT_WIDTH));
        let separator = edges(
            separator_x,
            draw.rcItem.top.saturating_add(px(6)),
            separator_x.saturating_add(separator_width),
            draw.rcItem.bottom.saturating_sub(px(6)),
        );
        shapes::fill(draw.hDC, &separator, palette.border);
        if focused && let Some((_, ink)) = contrast {
            let mut edit_bounds = draw.rcItem;
            edit_bounds.left += px(6);
            edit_bounds.right = separator_x - px(6);
            shapes::focus_underline(draw.hDC, edit_bounds, ink, 2);
        }
        true
    }

    pub(super) fn new(hwnd: HWND, frame: HWND) -> Self {
        Self {
            hwnd,
            frame,
            ..Default::default()
        }
    }

    fn shows_placeholder(&self) -> bool {
        !self.composing.get() && win32::window_text_len(self.hwnd) == 0
    }

    pub(super) fn placeholder_text(&self, focused: bool) -> &'static str {
        let (idle, active) = self.placeholder.get();
        if focused {
            active.unwrap_or(idle)
        } else {
            idle
        }
    }

    fn start_fade(&self, focused: bool) {
        let palette = active_palette();
        let animate = self.shows_placeholder()
            && !self.placeholder.get().0.is_empty()
            && palette.input_placeholder != palette.inline_completion
            && animation_setting_enabled(SPI_GETCLIENTAREAANIMATION)
            && unsafe { SetTimer(Some(self.hwnd), CUE_FADE_TIMER, 15, None) } != 0;
        self.set_fade(animate.then(|| CueFade::start(self.fade.get(), focused)));
    }

    fn set_fade(&self, next: Option<CueFade>) {
        if self.fade.replace(next).is_some() && next.is_none() {
            let _ = unsafe { KillTimer(Some(self.hwnd), CUE_FADE_TIMER) };
        }
    }

    fn paint_hint(&self, dc: HDC, completion: Option<RECT>) {
        if dc.is_invalid() {
            return;
        }
        let Some(rect) = win32::client_rect(self.hwnd) else {
            return;
        };
        let palette = active_palette();
        let font = HGDIOBJ(unsafe { win32::send(self.hwnd, WM_GETFONT, 0, 0) }.0 as _);
        paint_buffered(dc, rect, |dc| {
            shapes::fill(dc, &rect, palette.input);
            if let Some(suffix) = completion {
                let previous = self.painting_text.replace(true);
                unsafe {
                    DefSubclassProc(
                        self.hwnd,
                        WM_PRINTCLIENT,
                        WPARAM(dc.0 as usize),
                        LPARAM(PRF_CLIENT as isize),
                    );
                }
                self.painting_text.set(previous);
                let text = self.suffix.borrow();
                TextPainter::new(dc, font).text(
                    &text,
                    suffix,
                    palette.inline_completion,
                    DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
                    None,
                );
                if palette.inline_completion == palette.text {
                    // 대비 테마에서 제안과 입력 글자가 같은 색이어도 구분할 수 있도록 접미사에만 밑줄
                    let width = px(win32::measure_text_width(self.hwnd, font, &text));
                    let marked = RECT {
                        right: suffix.right.min(suffix.left + width),
                        ..suffix
                    };
                    shapes::focus_underline(dc, marked, palette.text, 1);
                }
                return;
            }
            let focused = unsafe { GetFocus() } == self.hwnd;
            let color = if let Some(fade) = self.fade.get() {
                fade.color(palette.input_placeholder, palette.inline_completion)
            } else if focused {
                palette.inline_completion
            } else {
                palette.input_placeholder
            };
            let frame = win32::control_rect_in_parent(self.hwnd, self.frame).unwrap_or(rect);
            TextPainter::new(dc, font).text(
                self.placeholder_text(focused),
                rect,
                color,
                SINGLE_LINE,
                Some(frame.top + frame.bottom - 1),
            );
        });
    }

    pub(super) fn suggestion_rect(&self) -> Option<RECT> {
        let edit = self.hwnd;
        unsafe {
            if GetFocus() != edit
                || !self.has_completion()
                || self.composing.get()
                || self.has_keyboard_highlight()
            {
                return None;
            }
            let (mut start, mut end) = (0u32, 0u32);
            win32::send(
                edit,
                EM_GETSEL,
                (&raw mut start) as usize,
                (&raw mut end) as isize,
            );
            if start != end || end as usize != win32::window_text_len(edit) {
                return None;
            }
            let mut caret = POINT::default();
            GetCaretPos(&mut caret).ok()?;
            let mut rect = win32::client_rect(edit)?;
            if !(rect.left..rect.right).contains(&caret.x) || caret.y >= rect.bottom {
                return None;
            }
            rect.left = caret.x;
            rect.top = caret.y;
            Some(rect)
        }
    }
    pub(super) fn handle(&self, message: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
        let hwnd = self.hwnd;
        let default = || unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        win32::redraw_frame_on_focus_change(self.frame, message);
        match message {
            WM_SEARCH_EDIT_BACKGROUND => {
                // EDIT는 클릭할 때도 배경을 지움. 직접 그린 안내 문구와 자동 완성 영역은 다음 프레임까지 유지
                if self.shows_placeholder() {
                    return LRESULT(1);
                }
                if !self.painting_text.get()
                    && let Some(r) = self.suggestion_rect()
                {
                    unsafe {
                        ExcludeClipRect(HDC(wparam.0 as _), r.left, r.top, r.right, r.bottom);
                    }
                }
                return LRESULT(0);
            }
            WM_TIMER if wparam.0 == CUE_FADE_TIMER => {
                let visible = self.shows_placeholder();
                if !visible || self.fade.get().is_some_and(CueFade::finished) {
                    self.set_fade(None);
                }
                if visible {
                    win32::invalidate_control(hwnd);
                }
                return LRESULT(0);
            }
            WM_ERASEBKGND | WM_PAINT | WM_PRINTCLIENT => {
                let completion = self.suggestion_rect();
                if completion.is_none() && !self.shows_placeholder() {
                    return default();
                }
                if message == WM_ERASEBKGND {
                    return LRESULT(1);
                }
                let draw = |dc| self.paint_hint(dc, completion);
                if message == WM_PAINT && wparam.0 == 0 {
                    win32::with_paint(hwnd, draw);
                } else {
                    draw(HDC(wparam.0 as _));
                }
                return LRESULT(0);
            }
            WM_IME_STARTCOMPOSITION => {
                self.just_focused.set(false);
                self.composing.set(true);
                self.set_fade(None);
            }
            WM_IME_ENDCOMPOSITION => self.composing.set(false),
            WM_SETFOCUS | WM_KILLFOCUS => {
                let focused = message == WM_SETFOCUS;
                if focused {
                    self.just_focused.set(true);
                    self.dismissed.set(false);
                } else {
                    self.composing.set(false);
                }
                self.start_fade(focused);
            }
            WM_LBUTTONDOWN => self.edit_at_caret(),
            WM_KEYDOWN
                if matches!(
                    VIRTUAL_KEY(wparam.0 as u16),
                    VK_LEFT | VK_RIGHT | VK_HOME | VK_END
                ) && win32::window_text_len(hwnd) != 0 =>
            {
                self.edit_at_caret();
            }
            WM_KEYDOWN | WM_CHAR => self.just_focused.set(false),
            WM_LBUTTONUP | EM_SETSEL | WM_SETTEXT => {}
            _ => return default(),
        }
        let result = default();
        if !matches!(message, WM_LBUTTONDOWN | WM_LBUTTONUP) || !self.shows_placeholder() {
            win32::invalidate_control(hwnd);
        }
        result
    }
}
