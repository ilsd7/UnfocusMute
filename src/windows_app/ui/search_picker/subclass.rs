use super::super::popup_list::RowImages;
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

pub(in super::super) fn row_images(hwnd: HWND) -> Option<Rc<RowImages>> {
    let data = SearchPicker::subclass_data(hwnd, SEARCH_SUBCLASS)?;
    // WM_DRAWITEM은 같은 UI 스레드에서 처리하므로 목록의 서브클래스에 보관한 Rc를 복제해 사용
    let windows = unsafe {
        let ptr = data as *const SearchPicker;
        Rc::increment_strong_count(ptr);
        Rc::from_raw(ptr)
    };
    let list = &windows.results;
    if list.hwnd != hwnd || !list.visible() {
        return None;
    }
    Some(
        list.images
            .borrow_mut()
            .get_or_insert_with(Rc::default)
            .clone(),
    )
}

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
        let is_edit = hwnd == windows.edit.hwnd;
        if destroying {
            clear_accessible_text(hwnd);
            if !is_edit {
                windows.results.images.take();
            }
            drop(windows);
            unsafe { DefSubclassProc(hwnd, message, wp, lp) }
        } else if is_edit {
            windows.edit.handle(message, wp, lp)
        } else {
            windows.handle_results(message, wp, lp)
        }
    }
}
