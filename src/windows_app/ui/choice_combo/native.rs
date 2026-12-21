use super::super::prelude::*;
use super::super::{popup_list as list_popup, win32::invalidate_control};
use super::{ChoiceCombo, Surface};
use std::cell::Cell;
use windows::Win32::UI::Controls::{COMBOBOXINFO, GetComboBoxInfo};

thread_local! {
    static KEYBOARD_CHOICE: Cell<HWND> = const { Cell::new(HWND(std::ptr::null_mut())) };
}

pub(super) fn install(combo: HWND, frame: HWND, surface: Surface) -> Result<()> {
    win32::set_hover_feedback(combo, frame, false);
    unsafe { ChoiceCombo::attach_subclass(combo, surface as usize, frame.0 as usize) }
        .context("install choice picker focus handler")
}

impl ChoiceCombo {
    pub(in super::super) fn selection_change(&mut self, notification: u16) -> Option<usize> {
        let next = match u32::from(notification) {
            CBN_DROPDOWN => {
                self.selection_at_open = Some(self.selected);
                return None;
            }
            CBN_CLOSEUP => {
                self.selection_at_open = None;
                if let Some(bounds) = self.tracking_bounds.take() {
                    self.layout_native(bounds);
                }
                invalidate_control(self.frame);
                return None;
            }
            CBN_SELENDCANCEL => {
                let original = self.selection_at_open.take()?;
                NativeItems::Combo(self.combo).select(Some(original));
                if self.surface == Surface::Toolbar && unsafe { GetFocus() } == self.combo {
                    win32::update_focus_cues(self.combo, UIS_CLEAR);
                }
                original
            }
            CBN_SELCHANGE
                if self.selection_at_open.is_some() && KEYBOARD_CHOICE.get() != self.combo =>
            {
                return None;
            }
            CBN_SELCHANGE | CBN_SELENDOK => NativeItems::Combo(self.combo).selected()?,
            _ => return None,
        };
        if next == self.selected || next >= self.labels.len() {
            return None;
        }
        self.selected = next;
        invalidate_control(self.frame);
        Some(next)
    }
}

pub(in super::super) fn dropped(hwnd: HWND) -> bool {
    unsafe { win32::send(hwnd, CB_GETDROPPEDSTATE, 0, 0).0 != 0 }
}

pub(super) fn popup_list(hwnd: HWND) -> Option<HWND> {
    let mut info = COMBOBOXINFO {
        cbSize: size_of::<COMBOBOXINFO>() as u32,
        ..Default::default()
    };
    unsafe { GetComboBoxInfo(hwnd, &mut info) }.ok()?;
    (!info.hwndList.is_invalid()).then_some(info.hwndList)
}

pub(in super::super) fn activate_with_key(hwnd: HWND, repeated: bool) -> bool {
    if popup_list(hwnd).is_none() {
        return false;
    }
    if !repeated {
        let (message, wp, lp) = if dropped(hwnd) {
            (WM_KEYDOWN, usize::from(VK_RETURN.0), 1)
        } else {
            (CB_SHOWDROPDOWN, 1, 0)
        };
        unsafe { win32::send(hwnd, message, wp, lp) };
    }
    true
}

impl Subclass for ChoiceCombo {
    unsafe fn handle(
        (hwnd, message, wparam, lparam): ControlMessage,
        subclass_id: usize,
        ref_data: usize,
    ) -> LRESULT {
        let frame = HWND(ref_data as _);
        let toolbar = subclass_id == Surface::Toolbar as usize;
        let native = || unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
        win32::redraw_frame_on_focus_change(frame, message);
        match message {
            WM_WINDOWPOSCHANGING if toolbar => {
                let result = native();
                // 목록이 닫힐 때 예전 너비로 돌아가면서 화살표가 입력란 밖으로 튈 수 있음
                if let Some(pos) = unsafe { (lparam.0 as *mut WINDOWPOS).as_mut() }
                    && !pos.flags.contains(SWP_NOSIZE)
                    && let Some(field) = win32::client_rect(frame)
                {
                    pos.cx = field.right;
                }
                return result;
            }
            // 목록을 연 상태에서 WM_SIZE를 기본 처리하면 목록이 닫힘
            WM_SIZE if toolbar && dropped(hwnd) => return LRESULT(0),
            WM_KEYDOWN | WM_SYSKEYDOWN | WM_CHAR | WM_SYSCHAR => {
                let previous = KEYBOARD_CHOICE.replace(hwnd);
                let result = native();
                KEYBOARD_CHOICE.set(previous);
                return result;
            }
            WM_UPDATEUISTATE => {
                let result = native();
                invalidate_control(frame);
                return result;
            }
            WM_CTLCOLORLISTBOX => return list_popup::control_color(wparam),
            WM_NCDESTROY if toolbar => win32::clear_accessible_text(hwnd),
            _ => {}
        }
        native()
    }
}
