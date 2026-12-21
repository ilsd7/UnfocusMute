use super::super::prelude::*;
use super::{rtl_text_format, with_utf16};
use crate::windows_app::ui::theme::logical_px_covering;

pub(in super::super) struct DeviceContext {
    owner: Option<HWND>,
    dc: HDC,
}

impl DeviceContext {
    pub(in super::super) fn client(hwnd: HWND) -> Option<Self> {
        Self::from_handle(unsafe { GetDC(Some(hwnd)) }, Some(hwnd))
    }

    pub(in super::super) fn window(hwnd: HWND) -> Option<Self> {
        Self::from_handle(unsafe { GetWindowDC(Some(hwnd)) }, Some(hwnd))
    }

    pub(in super::super) fn compatible(destination: HDC) -> Option<Self> {
        Self::from_handle(unsafe { CreateCompatibleDC(Some(destination)) }, None)
    }

    fn from_handle(dc: HDC, owner: Option<HWND>) -> Option<Self> {
        (!dc.0.is_null()).then(|| Self { owner, dc })
    }

    pub(in super::super) fn handle(&self) -> HDC {
        self.dc
    }
}

impl Drop for DeviceContext {
    fn drop(&mut self) {
        unsafe {
            if let Some(hwnd) = self.owner {
                let _ = ReleaseDC(Some(hwnd), self.dc);
            } else {
                let _ = DeleteDC(self.dc);
            }
        }
    }
}

pub(in super::super) fn with_saved_dc(dc: HDC, draw: impl FnOnce()) -> bool {
    let saved = unsafe { SaveDC(dc) };
    if saved == 0 {
        return false;
    }
    draw();
    unsafe {
        let _ = RestoreDC(dc, saved);
    }
    true
}

pub(in super::super) struct SelectedGdiObject {
    hdc: HDC,
    previous: HGDIOBJ,
}

impl SelectedGdiObject {
    pub(in super::super) fn select(hdc: HDC, object: HGDIOBJ) -> Self {
        Self {
            hdc,
            previous: unsafe { SelectObject(hdc, object) },
        }
    }

    pub(in super::super) fn try_select(hdc: HDC, object: HGDIOBJ) -> Option<Self> {
        let selection = Self::select(hdc, object);
        (!selection.previous.0.is_null()).then_some(selection)
    }
}

impl Drop for SelectedGdiObject {
    fn drop(&mut self) {
        if !self.previous.0.is_null() {
            unsafe {
                let _ = SelectObject(self.hdc, self.previous);
            }
        }
    }
}

/// DC를 반환하기 전에 원래 글꼴이 복원되도록 선택 가드를 앞에 둠
pub(in super::super) struct TextMeasure(Option<(SelectedGdiObject, DeviceContext)>);

impl TextMeasure {
    pub(in super::super) fn new(hwnd: HWND, font: HGDIOBJ) -> Self {
        Self(
            DeviceContext::client(hwnd)
                .map(|dc| (SelectedGdiObject::select(dc.handle(), font), dc)),
        )
    }

    fn dc(&self) -> Option<HDC> {
        self.0.as_ref().map(|(_, dc)| dc.handle())
    }

    pub(in super::super) fn width(&self, text: &str) -> i32 {
        self.width_px(text, None)
            .map(logical_px_covering)
            .unwrap_or_else(|| text.chars().count() as i32 * 8)
    }

    fn width_px(&self, text: &str, suffix: Option<u16>) -> Option<i32> {
        if text.is_empty() {
            return Some(0);
        }
        let dc = self.dc()?;
        with_utf16(text, suffix, &mut [0; 256], |wide| {
            selected_line_width(dc, wide)
        })
    }

    pub(in super::super) fn wrapped_height_px(&self, text: &str, width_px: i32, rtl: bool) -> i32 {
        let Some(dc) = self.dc().filter(|_| !text.is_empty()) else {
            return 0;
        };
        with_utf16(text, None, &mut [0; 256], |wide| {
            let (_, bounds) = measure_selected_text(
                dc,
                wide,
                width_px.max(1),
                DT_WORDBREAK | DT_NOPREFIX | rtl_text_format(rtl),
            );
            rect_size(bounds).1
        })
    }
}

pub(in super::super) fn measure_text_width(hwnd: HWND, font: HGDIOBJ, text: &str) -> i32 {
    TextMeasure::new(hwnd, font).width(text)
}

#[derive(Clone, Copy)]
pub(in super::super) struct LineMetrics {
    pub(in super::super) height: i32,
    pub(super) body_center_twice: i32,
}

pub(in super::super) fn font_line_metrics(hwnd: HWND, font: HGDIOBJ) -> Option<LineMetrics> {
    selected_font_line_metrics(TextMeasure::new(hwnd, font).dc()?)
}

pub(in super::super) fn measure_menu_text(
    hwnd: HWND,
    font: HGDIOBJ,
    text: &mut [u16],
    scale: fn(i32) -> i32,
) -> (i32, Option<i32>) {
    let fallback = scale(text.len() as i32 * 8);
    let measure = TextMeasure::new(hwnd, font);
    let Some(dc) = measure.dc() else {
        return (fallback, None);
    };
    let width = selected_line_width(dc, text).unwrap_or(fallback);
    (
        width,
        selected_font_line_metrics(dc).map(|line| line.height),
    )
}

fn selected_font_line_metrics(dc: HDC) -> Option<LineMetrics> {
    let mut metrics = TEXTMETRICW::default();
    unsafe { GetTextMetricsW(dc, &mut metrics).as_bool() }.then_some(LineMetrics {
        height: metrics.tmHeight.max(1),
        // 입력 중 글자가 흔들리지 않도록 글꼴의 위쪽 내부 여백과 기준선 사이를 기준으로 정렬
        body_center_twice: metrics.tmInternalLeading + metrics.tmAscent,
    })
}

pub(in super::super) fn measure_padded_text_width_px(hwnd: HWND, font: HGDIOBJ, text: &str) -> i32 {
    // 힌디어 모음 부호처럼 글자 폭을 넘는 획을 위해 같은 글꼴의 공백 한 칸까지 측정
    TextMeasure::new(hwnd, font)
        .width_px(text, Some(u16::from(b' ')))
        .unwrap_or_else(|| px((text.chars().count() as i32 + 1) * 8))
}

fn selected_line_width(dc: HDC, wide: &mut [u16]) -> Option<i32> {
    if wide.is_empty() {
        return Some(0);
    }
    let (height, measured) = measure_selected_text(dc, wide, 0, DT_SINGLELINE | DT_NOPREFIX);
    (height > 0).then_some(measured.right - measured.left)
}

pub(in super::super) fn measure_selected_text(
    dc: HDC,
    text: &mut [u16],
    width: i32,
    format: DRAW_TEXT_FORMAT,
) -> (i32, RECT) {
    let mut bounds = edges(0, 0, width, 0);
    let height = unsafe { DrawTextW(dc, text, &mut bounds, format | DT_CALCRECT) };
    (height, bounds)
}

pub(in super::super) fn set_transparent_text(dc: HDC, color: COLORREF) {
    unsafe {
        let _ = SetBkMode(dc, TRANSPARENT);
        let _ = SetTextColor(dc, color);
    }
}

pub(in super::super) fn with_paint(hwnd: HWND, draw: impl FnOnce(HDC)) {
    let mut session = PaintSession {
        hwnd,
        paint: PAINTSTRUCT::default(),
    };
    let dc = unsafe { BeginPaint(hwnd, &mut session.paint) };
    draw(dc);
}

struct PaintSession {
    hwnd: HWND,
    paint: PAINTSTRUCT,
}

impl Drop for PaintSession {
    fn drop(&mut self) {
        unsafe {
            let _ = EndPaint(self.hwnd, &self.paint);
        }
    }
}
