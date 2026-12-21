use super::super::prelude::*;
use super::SearchPicker;
use super::win32::clear_accessible_text;
use std::rc::Rc;

impl SearchPicker {
    pub(super) fn attach(self) -> Result<Rc<Self>> {
        let windows = Rc::new(self);
        for (hwnd, error) in [
            (windows.edit.hwnd, "install process search edit handler"),
            (
                windows.results.hwnd,
                "install process search results handler",
            ),
        ] {
            let data = Rc::into_raw(Rc::clone(&windows));
            unsafe { Self::attach_subclass(hwnd, SEARCH_SUBCLASS, data as usize) }
                .context(error)
                .inspect_err(|_| unsafe { drop(Rc::from_raw(data)) })?;
        }
        Ok(windows)
    }
}

const SEARCH_SUBCLASS: usize = 1;

impl Subclass for SearchPicker {
    unsafe fn handle((hwnd, message, wp, lp): ControlMessage, _: usize, data: usize) -> LRESULT {
        let ptr = data as *const SearchPicker;
        let destroying = message == WM_NCDESTROY;
        let windows = unsafe {
            // 처리 도중 창이 닫힐 수 있어 별도 참조를 잡아 둠. WM_NCDESTROY에서는 등록할 때 넘긴 참조를 회수
            if !destroying {
                Rc::increment_strong_count(ptr);
            }
            Rc::from_raw(ptr)
        };
        if destroying {
            clear_accessible_text(hwnd);
            drop(windows);
            unsafe { DefSubclassProc(hwnd, message, wp, lp) }
        } else if hwnd == windows.edit.hwnd {
            windows.edit.handle(message, wp, lp)
        } else {
            windows.handle_results(message, wp, lp)
        }
    }
}
