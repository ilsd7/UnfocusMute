use super::super::prelude::*;
use windows::Win32::UI::Shell::GetWindowSubclass;

pub(in super::super) type ControlMessage = (HWND, u32, WPARAM, LPARAM);

pub(in super::super) trait Subclass: Sized {
    /// 데이터에 포인터를 넘기면 WM_NCDESTROY 처리까지 유효해야 함
    unsafe fn attach_subclass(hwnd: HWND, id: usize, data: usize) -> Option<()> {
        unsafe { SetWindowSubclass(hwnd, Some(dispatch::<Self>), id, data) }
            .as_bool()
            .then_some(())
    }

    fn subclass_data(hwnd: HWND, id: usize) -> Option<usize> {
        let mut data = 0;
        unsafe { GetWindowSubclass(hwnd, Some(dispatch::<Self>), id, Some(&mut data)) }
            .as_bool()
            .then_some(data)
    }

    unsafe fn handle(msg: ControlMessage, id: usize, data: usize) -> LRESULT;
}

unsafe extern "system" fn dispatch<S: Subclass>(
    hwnd: HWND,
    message: u32,
    wp: WPARAM,
    lp: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    // 정리 중에 메시지가 다시 와도 같은 창의 데이터를 두 번 해제하지 않도록 먼저 분리
    if message == WM_NCDESTROY {
        let _ = unsafe { RemoveWindowSubclass(hwnd, Some(dispatch::<S>), id) };
    }
    unsafe { S::handle((hwnd, message, wp, lp), id, data) }
}
