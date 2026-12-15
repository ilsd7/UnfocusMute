use super::super::prelude::*;
use super::TargetList;
use super::model::{TARGET_NOTE_ROW_HEIGHT, TARGET_PLAIN_ROW_HEIGHT};
use std::ops::Range;

const LEGACY_MAX_ROW_HEIGHT: i32 = 255;

impl TargetList {
    pub(in super::super) fn measure_height(&self, row: usize, fallback: i32) -> i32 {
        px(match self.preview(row) {
            None => fallback,
            Some((entry, t)) if entry.app_name().is_none() && t.note.is_none() => {
                TARGET_PLAIN_ROW_HEIGHT
            }
            Some(_) => TARGET_NOTE_ROW_HEIGHT,
        })
    }

    pub(in super::super) fn sync_heights(&mut self, changed: Range<usize>) {
        let list = self.hwnd;
        if list.is_invalid() {
            return;
        }
        let count = self.rows.len();
        let rows = if std::mem::take(&mut self.retry_row_heights) {
            0..count
        } else {
            changed.start..changed.end.min(count)
        };
        for row in rows {
            let height = self.measure_height(row, TARGET_PLAIN_ROW_HEIGHT);
            if self.rows[row].requested_height == height {
                continue;
            }
            let set_height = |pixels: i32| unsafe {
                win32::send(list, LB_SETITEMHEIGHT, row, pixels as isize).0 != LB_ERR as isize
            };
            // 구형 목록은 255px을 넘는 행 높이를 거부함
            if set_height(height)
                || (height > LEGACY_MAX_ROW_HEIGHT && set_height(LEGACY_MAX_ROW_HEIGHT))
            {
                self.rows[row].requested_height = height;
            } else {
                self.retry_row_heights = true;
            }
        }
    }
}

#[cfg(test)]
mod tests;
