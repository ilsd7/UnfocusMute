use super::super::{
    AppWindow,
    target_model::{TARGET_PLAIN_ROW_HEIGHT, target_row_height},
    theme::px,
    win32,
};
use std::ops::Range;
use windows::Win32::UI::WindowsAndMessaging::{LB_ERR, LB_SETITEMHEIGHT};

const LEGACY_MAX_ROW_HEIGHT: i32 = 255;

impl AppWindow {
    pub(in crate::windows_app::ui) fn measure_target_height(
        &self,
        row: usize,
        fallback: i32,
    ) -> i32 {
        px(self
            .preview_target(row)
            .map_or(fallback, |(_, target)| target_row_height(target)))
    }

    pub(in crate::windows_app::ui) fn sync_target_row_heights(&mut self, changed: Range<usize>) {
        let list = self.controls.target_list;
        if list.is_invalid() {
            return;
        }
        let count = self.target_list.rows.len();
        let rows = if std::mem::take(&mut self.target_list.retry_row_heights) {
            0..count
        } else {
            changed.start..changed.end.min(count)
        };
        for row in rows {
            let height = self.measure_target_height(row, TARGET_PLAIN_ROW_HEIGHT);
            if self.target_list.rows[row].requested_height == height {
                continue;
            }
            let set_height = |pixels: i32| unsafe {
                win32::send(list, LB_SETITEMHEIGHT, row, pixels as isize).0 != LB_ERR as isize
            };
            // 구형 목록은 255px을 넘는 행 높이를 거부함
            if set_height(height)
                || (height > LEGACY_MAX_ROW_HEIGHT && set_height(LEGACY_MAX_ROW_HEIGHT))
            {
                self.target_list.rows[row].requested_height = height;
            } else {
                self.target_list.retry_row_heights = true;
            }
        }
    }
}

#[cfg(test)]
mod tests;
