use super::super::popup_list::RowImages;
use super::win32::{attach_subclass, clear_accessible_text};
use super::{ResultsList, SearchEdit};
use crate::windows_app::error::Result;
use std::rc::Rc;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, GetWindowSubclass, RemoveWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::WM_NCDESTROY;

pub(super) struct SearchWindows {
    pub(super) parent: HWND,
    pub(super) edit: SearchEdit,
    pub(super) toggle: HWND,
    pub(super) results: ResultsList,
}

impl SearchWindows {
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
            if let Err(error) = unsafe {
                attach_subclass(hwnd, Some(dispatch), SEARCH_SUBCLASS, data as usize, error)
            } {
                unsafe { drop(Rc::from_raw(data)) };
                return Err(error);
            }
        }
        Ok(windows)
    }
}

const SEARCH_SUBCLASS: usize = 1;

pub(in crate::windows_app::ui) fn row_images(hwnd: HWND) -> Option<Rc<RowImages>> {
    let mut data = 0;
    if !unsafe { GetWindowSubclass(hwnd, Some(dispatch), SEARCH_SUBCLASS, Some(&mut data)) }
        .as_bool()
    {
        return None;
    }
    // WM_DRAWITEM은 같은 UI 스레드에서 처리하므로 목록의 서브클래스에 보관한 Rc를 복제해 사용
    let windows = unsafe {
        let ptr = data as *const SearchWindows;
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

unsafe extern "system" fn dispatch(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    let ptr = data as *const SearchWindows;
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
        let _ = unsafe { RemoveWindowSubclass(hwnd, Some(dispatch), id) };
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
