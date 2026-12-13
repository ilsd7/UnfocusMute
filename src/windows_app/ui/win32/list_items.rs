use super::super::prelude::*;
use super::native_text::with_wide_text;
use super::{loword, send};

#[derive(Clone, Copy)]
pub(in super::super) enum NativeItems {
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
    pub(in super::super) fn reset(self) {
        self.message(LB_RESETCONTENT, CB_RESETCONTENT, 0, 0);
    }
    pub(in super::super) fn set_row_height(self, height: i32) {
        self.message(LB_SETITEMHEIGHT, CB_SETITEMHEIGHT, 0, height as isize);
    }
    pub(in super::super) fn count(self) -> usize {
        usize::try_from(self.message(LB_GETCOUNT, CB_GETCOUNT, 0, 0)).unwrap_or_default()
    }
    pub(in super::super) fn selected(self) -> Option<usize> {
        usize::try_from(self.message(LB_GETCURSEL, CB_GETCURSEL, 0, 0)).ok()
    }
    pub(in super::super) fn select(self, row: Option<usize>) {
        self.message(LB_SETCURSEL, CB_SETCURSEL, row.unwrap_or(usize::MAX), 0);
    }
    pub(in super::super) fn select_if_changed(self, row: Option<usize>) {
        if self.selected() != row {
            self.select(row);
        }
    }
    pub(in super::super) fn label(self, index: usize) -> Vec<u16> {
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
    pub(in super::super) fn reset_with_capacity(self, count: usize, bytes: usize) {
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
    // 항목 삭제와 삽입을 합쳐도 전체를 다시 넣는 것보다 적을 때만 부분 갱신
    pub(in super::super) fn patch(
        self,
        change: super::super::RowChange,
        after: usize,
        mut insert: impl FnMut(usize, Option<usize>) -> bool,
    ) -> bool {
        let removed = change.removed();
        if removed.len() >= change.first + change.suffix || self.count() != change.before {
            return false;
        }
        for i in removed.rev() {
            if self.message(LB_DELETESTRING, CB_DELETESTRING, i, 0) < 0 {
                return false;
            }
        }
        change
            .inserted(after)
            .all(|i| insert(i, (change.suffix != 0).then_some(i)))
    }

    pub(in super::super) fn add(self, text: &str) -> Option<usize> {
        self.insert(None, text)
    }

    pub(in super::super) fn insert(self, index: Option<usize>, text: &str) -> Option<usize> {
        let (list, combo, row) = match index {
            Some(i) => (LB_INSERTSTRING, CB_INSERTSTRING, i),
            None => (LB_ADDSTRING, CB_ADDSTRING, 0),
        };
        with_wide_text(text, |wide| {
            usize::try_from(self.message(list, combo, row, wide.as_ptr() as isize)).ok()
        })
    }
}

pub(in super::super) fn list_item_at(hwnd: HWND, point: LPARAM) -> Option<usize> {
    let hit = unsafe { send(hwnd, LB_ITEMFROMPOINT, 0, point.0) };
    list_hit_index(hit.0)
}

pub(in super::super) fn list_item_rect(hwnd: HWND, index: usize) -> Option<RECT> {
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
