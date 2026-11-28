use super::with_wide_text;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Accessibility::{
    CAccPropServices, IAccPropServices, NotifyWinEvent, PROPID_ACC_DESCRIPTION, PROPID_ACC_NAME,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_OBJECT_DESCRIPTIONCHANGE, EVENT_OBJECT_NAMECHANGE, IsWindowVisible,
    OBJID_CLIENT,
};
use windows::core::GUID;

pub(crate) fn accessibility_properties() -> Option<IAccPropServices> {
    unsafe { CoCreateInstance(&CAccPropServices, None, CLSCTX_INPROC_SERVER) }.ok()
}

#[derive(Clone, Copy)]
pub(crate) struct AccessibleText {
    child: u32,
    property: GUID,
    event: u32,
}

impl AccessibleText {
    const NAME: Self = Self {
        child: CHILDID_SELF,
        property: PROPID_ACC_NAME,
        event: EVENT_OBJECT_NAMECHANGE,
    };

    pub(crate) const DESCRIPTION: Self = Self {
        child: CHILDID_SELF,
        property: PROPID_ACC_DESCRIPTION,
        event: EVENT_OBJECT_DESCRIPTIONCHANGE,
    };

    pub(crate) fn row_description(index: usize) -> Self {
        Self {
            // MSAA 목록의 첫 항목 번호는 1
            child: index as u32 + 1,
            ..Self::DESCRIPTION
        }
    }

    pub(crate) fn set(self, service: &IAccPropServices, hwnd: HWND, text: &str) -> bool {
        with_wide_text(text, |wide| unsafe {
            service.SetHwndPropStr(hwnd, OBJID_CLIENT.0 as u32, self.child, self.property, wide)
        })
        .is_ok()
    }

    pub(crate) fn clear(self, service: &IAccPropServices, hwnd: HWND) -> bool {
        unsafe { service.ClearHwndProps(hwnd, OBJID_CLIENT.0 as u32, self.child, &[self.property]) }
            .is_ok()
    }

    pub(crate) fn notify(self, hwnd: HWND) {
        unsafe { NotifyWinEvent(self.event, hwnd, OBJID_CLIENT.0, self.child as i32) };
    }

    pub(crate) fn update_control(self, hwnd: HWND, text: Option<&str>) {
        if !hwnd.is_invalid()
            && let Some(service) = accessibility_properties()
        {
            let updated = match text {
                Some(text) => self.set(&service, hwnd, text),
                None => self.clear(&service, hwnd),
            };
            // 숨은 컨트롤은 다시 보일 때 보조 기술이 읽으므로 변경 알림은 생략
            if updated && unsafe { IsWindowVisible(hwnd).as_bool() } {
                self.notify(hwnd);
            }
        }
    }
}

pub(crate) fn set_accessible_name(hwnd: HWND, name: &str) {
    AccessibleText::NAME.update_control(hwnd, Some(name));
}

// HWND가 재사용될 때 이전 컨트롤의 이름이나 설명이 남지 않도록 WM_NCDESTROY에서 해제
pub(crate) fn clear_accessible_text(hwnd: HWND) {
    if let Some(service) = accessibility_properties() {
        unsafe {
            let _ = service.ClearHwndProps(
                hwnd,
                OBJID_CLIENT.0 as u32,
                CHILDID_SELF,
                &[PROPID_ACC_NAME, PROPID_ACC_DESCRIPTION],
            );
        }
    }
}
