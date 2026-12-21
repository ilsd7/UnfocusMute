use super::{Edge, SPREAD};
use crate::windows_app::ui::{
    geometry::position_pixels, memory_bitmap::MemoryBitmap, prelude::*, theme,
};
use windows::Win32::System::Threading::GetCurrentThreadId;

const LAYER: PCWSTR = w!("UnfocusMute.PopupShadow");

fn local_layer(handle: HANDLE) -> Option<HWND> {
    let shadow = HWND(handle.0);
    (!shadow.is_invalid()
        && unsafe { GetWindowThreadProcessId(shadow, None) == GetCurrentThreadId() })
    .then_some(shadow)
}

impl Edge {
    // Windows가 펼침 효과 중에 기본 그림자를 다시 그리므로 표시 직전에만 생성을 막음
    pub(in crate::windows_app::ui) fn changing(
        self,
        hwnd: HWND,
        owner: HWND,
        flags: SET_WINDOW_POS_FLAGS,
    ) {
        if flags.contains(SWP_HIDEWINDOW) {
            self.close(hwnd);
            return;
        }
        if !flags.contains(SWP_SHOWWINDOW)
            || theme::high_contrast_is_enabled_or_unknown()
            || local_layer(unsafe { GetPropW(hwnd, LAYER) }).is_some()
        {
            return;
        }
        let style = unsafe { GetClassLongW(hwnd, GCL_STYLE) };
        if self.has_system_shadow() && style & CS_DROPSHADOW.0 == 0 {
            return;
        }
        let flags = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        let Ok(shadow) = (unsafe {
            CreateWindowExW(
                flags,
                w!("STATIC"),
                PCWSTR::null(),
                WS_POPUP | WS_DISABLED,
                0,
                0,
                0,
                0,
                Some(owner),
                None,
                None,
                None,
            )
        }) else {
            return;
        };
        unsafe {
            if SetPropW(hwnd, LAYER, Some(HANDLE(shadow.0))).is_err()
                || (self.has_system_shadow()
                    && SetClassLongW(hwnd, GCL_STYLE, (style & !CS_DROPSHADOW.0) as i32) == 0)
            {
                let _ = RemovePropW(hwnd, LAYER);
                let _ = DestroyWindow(shadow);
            }
        }
    }

    // 같은 프로세스의 트레이 메뉴도 같은 창 클래스를 쓰므로 표시 직후 복원
    fn restore(self, hwnd: HWND) {
        if !self.has_system_shadow() {
            return;
        }
        let style = unsafe { GetClassLongW(hwnd, GCL_STYLE) };
        if style & CS_DROPSHADOW.0 == 0 {
            unsafe { SetClassLongW(hwnd, GCL_STYLE, (style | CS_DROPSHADOW.0) as i32) };
        }
    }

    pub(in crate::windows_app::ui) fn close(self, hwnd: HWND) {
        // 소유자가 먼저 닫혀 그림자 창이 사라져도 속성 제거와 클래스 스타일 복원은 필요
        if let Ok(handle) = unsafe { RemovePropW(hwnd, LAYER) } {
            self.restore(hwnd);
            if let Some(shadow) = local_layer(handle) {
                let _ = unsafe { DestroyWindow(shadow) };
            }
        }
    }

    pub(in crate::windows_app::ui) fn place(self, hwnd: HWND, bounds: RECT, window: RECT) {
        let Some(shadow) = local_layer(unsafe { GetPropW(hwnd, LAYER) }) else {
            return;
        };
        if theme::high_contrast_is_enabled_or_unknown() {
            self.close(hwnd);
            return;
        }
        let visible = unsafe { IsWindowVisible(shadow) }.as_bool();
        if !visible {
            self.restore(hwnd);
        }
        let (width, height) = rect_size(bounds);
        if width <= 0 || height <= 0 {
            return;
        }
        let pos = point(window.left + bounds.left, window.top + bounds.top);
        let spread = if self.has_system_shadow() && theme::popup_shadows_enabled() {
            SPREAD
        } else {
            0
        };
        let size = SIZE {
            cx: width + spread,
            cy: height + spread,
        };
        let target = edges(pos.x, pos.y, pos.x + size.cx, pos.y + size.cy);
        if visible && win32::window_rect(shadow) == Some(target) {
            return;
        }
        // 펼쳐지는 목록은 최종 높이로 한 번 할당한 뒤 각 프레임에 재사용
        let capacity = (rect_size(window).1 + spread).max(size.cy);
        let Some(mut image) = MemoryBitmap::scratch(HDC::default(), size.cx, capacity) else {
            return;
        };
        let rect = edges(0, 0, width, height);
        self.paint_layer(&mut image, rect, spread);
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let result = unsafe {
            UpdateLayeredWindow(
                shadow,
                None,
                Some(&pos),
                Some(&size),
                Some(image.dc()),
                Some(&POINT::default()),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };
        if size.cy < capacity {
            image.recycle();
        }
        if result.is_ok() && !visible {
            let _ = position_pixels(
                shadow,
                [0; 4],
                Some(hwnd),
                SWP_NOOWNERZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
    }
}
