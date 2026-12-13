use super::{ConfigFileStamp, try_config_file_stamp};
use crate::wide::path_to_wide;
use std::path::Path;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
use windows::Win32::Storage::FileSystem::{
    FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE, FILE_NOTIFY_CHANGE_SIZE,
    FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
};
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::core::PCWSTR;

#[derive(Default)]
pub(crate) struct ConfigStampCache {
    change_notification: Option<ChangeNotification>,
    stamp: Option<ConfigFileStamp>,
}

struct ChangeNotification(HANDLE);

impl Drop for ChangeNotification {
    fn drop(&mut self) {
        let _ = unsafe { FindCloseChangeNotification(self.0) };
    }
}

impl ConfigStampCache {
    pub(crate) fn current(&mut self, path: &Path) -> Option<ConfigFileStamp> {
        if let Some(notification) = &self.change_notification {
            match unsafe { WaitForSingleObject(notification.0, 0) } {
                WAIT_TIMEOUT => return self.stamp.clone(),
                WAIT_OBJECT_0 if unsafe { FindNextChangeNotification(notification.0) }.is_ok() => {}
                _ => self.change_notification = None,
            }
        }

        if self.change_notification.is_none()
            && let Some(parent) = path.parent()
        {
            let parent = path_to_wide(parent);
            let filter = FILE_NOTIFY_CHANGE_FILE_NAME
                | FILE_NOTIFY_CHANGE_LAST_WRITE
                | FILE_NOTIFY_CHANGE_SIZE;
            self.change_notification =
                unsafe { FindFirstChangeNotificationW(PCWSTR(parent.as_ptr()), false, filter) }
                    .ok()
                    .map(ChangeNotification);
        }

        self.stamp = try_config_file_stamp(path).unwrap_or_else(|_| {
            // 파일을 못 읽었으면 변경 알림이 다시 오지 않아도 재시도
            self.change_notification = None;
            None
        });
        self.stamp.clone()
    }
}
