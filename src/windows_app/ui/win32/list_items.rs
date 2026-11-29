use super::native_text::with_wide_text;
use super::{loword, send};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    CB_ADDSTRING, CB_GETCOUNT, CB_GETCURSEL, CB_INITSTORAGE, CB_RESETCONTENT, CB_SETCURSEL,
    CB_SETITEMHEIGHT, LB_ADDSTRING, LB_GETCOUNT, LB_GETCURSEL, LB_GETITEMRECT, LB_INITSTORAGE,
    LB_ITEMFROMPOINT, LB_RESETCONTENT, LB_SETCURSEL, LB_SETITEMHEIGHT,
};

#[derive(Clone, Copy)]
pub(crate) enum NativeItems {
    List(HWND),
    Combo(HWND),
}

impl NativeItems {
    fn message(self, list: u32, combo: u32, wparam: usize, lparam: isize) -> isize {
        let (hwnd, id) = match self {
            Self::List(hwnd) => (hwnd, list),
            Self::Combo(hwnd) => (hwnd, combo),
        };
        unsafe { send(hwnd, id, wparam, lparam).0 }
    }
    pub(crate) fn reset(self) {
        self.message(LB_RESETCONTENT, CB_RESETCONTENT, 0, 0);
    }
    pub(crate) fn set_row_height(self, height: i32) {
        self.message(LB_SETITEMHEIGHT, CB_SETITEMHEIGHT, 0, height as isize);
    }
    pub(crate) fn count(self) -> usize {
        usize::try_from(self.message(LB_GETCOUNT, CB_GETCOUNT, 0, 0)).unwrap_or_default()
    }
    pub(crate) fn selected(self) -> Option<usize> {
        usize::try_from(self.message(LB_GETCURSEL, CB_GETCURSEL, 0, 0)).ok()
    }
    pub(crate) fn select(self, row: Option<usize>) {
        self.message(LB_SETCURSEL, CB_SETCURSEL, row.unwrap_or(usize::MAX), 0);
    }
    pub(crate) fn select_if_changed(self, row: Option<usize>) {
        if self.selected() != row {
            self.select(row);
        }
    }
    pub(crate) fn label(self, index: usize) -> Vec<u16> {
        use windows::Win32::UI::WindowsAndMessaging::{
            CB_GETLBTEXT, CB_GETLBTEXTLEN, LB_GETTEXT, LB_GETTEXTLEN,
        };
        let Ok(len) = usize::try_from(self.message(LB_GETTEXTLEN, CB_GETLBTEXTLEN, index, 0))
        else {
            return Vec::new();
        };
        // 말줄임을 그리는 DrawTextW가 같은 버퍼에 쓸 네 글자와 끝의 널 문자
        let mut text = vec![0; len + 5];
        let copied = self.message(LB_GETTEXT, CB_GETLBTEXT, index, text.as_mut_ptr() as isize);
        text.truncate(usize::try_from(copied).unwrap_or(0));
        text
    }
    pub(crate) fn reset_with_capacity(self, count: usize, bytes: usize) {
        self.reset();
        if count != 0 {
            self.message(
                LB_INITSTORAGE,
                CB_INITSTORAGE,
                count,
                isize::try_from(bytes).unwrap_or(isize::MAX),
            );
        }
    }
    pub(crate) fn add(self, text: &str) -> Option<usize> {
        with_wide_text(text, |wide| {
            usize::try_from(self.message(LB_ADDSTRING, CB_ADDSTRING, 0, wide.as_ptr() as isize))
                .ok()
        })
    }
}

pub(crate) fn list_item_at(hwnd: HWND, point: LPARAM) -> Option<usize> {
    let hit = unsafe { send(hwnd, LB_ITEMFROMPOINT, 0, point.0) };
    list_hit_index(hit.0)
}

pub(crate) fn list_item_rect(hwnd: HWND, index: usize) -> Option<RECT> {
    let mut rect = RECT::default();
    let result = unsafe { send(hwnd, LB_GETITEMRECT, index, (&raw mut rect) as isize) };
    (result.0 >= 0).then_some(rect)
}

fn list_hit_index(hit: isize) -> Option<usize> {
    (hit & (1 << 16) == 0).then_some(loword(hit as u32) as usize)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn item_from_point_rejects_coordinates_outside_results() {
        assert_eq!(list_hit_index(3), Some(3));
        assert_eq!(list_hit_index(1 << 16 | 3), None);
    }
}
