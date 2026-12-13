use super::AppWindow;
use super::win32::{AccessibleText, NativeItems, storage_bytes_hint, text_reads_rtl};
use crate::config::{AppConfig, TargetProcess};
use crate::i18n::Strings;
use crate::windows_app::audio::MuteRecovery;
use std::cell::{Cell, OnceCell};
use std::ops::Range;
use std::rc::Rc;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::IAccPropServices;

pub(super) const TARGET_PLAIN_ROW_HEIGHT: i32 = 36;
pub(super) const TARGET_NOTE_ROW_HEIGHT: i32 = 48;

#[derive(Default)]
pub(super) struct TargetList {
    pub(super) rows: Vec<TargetRow>,
    pub(super) bottom_row: Rc<Cell<Option<usize>>>,
    pub(super) muted_count: usize,
    pub(super) retry_row_heights: bool,
    properties: OnceCell<Option<IAccPropServices>>,
}

#[derive(Default)]
pub(super) struct TargetRow {
    pub(super) index: usize,
    label: String,
    identity: Range<usize>,
    pub(super) requested_height: i32,
    pub(super) muted: bool,
    pub(super) note_rtl: bool,
    // 스크린 리더에 마지막으로 반영한 음소거 상태
    described_mute: Option<bool>,
}

impl TargetRow {
    pub(super) fn identity(&self) -> &str {
        &self.label[self.identity.clone()]
    }
}

impl TargetList {
    pub(super) fn rebuild(&mut self, config: &AppConfig) -> usize {
        self.rows
            .resize_with(config.targets.len(), TargetRow::default);
        let paused = config.language.strings().target_paused_prefix();
        let rtl = config.language.is_rtl();
        let order = config
            .custom_target_order
            .then(|| config.target_display_order());
        let mut storage_bytes = 0;
        for (i, row) in self.rows.iter_mut().enumerate() {
            let index = order.as_ref().map_or(i, |order| order[i]);
            let target = &config.targets[index];
            let mut label = std::mem::take(&mut row.label);
            label.clear();
            if !target.enabled {
                label.push_str(paused);
            }
            let start = label.len();
            target.push_identity_into(&mut label);
            let identity = start..label.len();
            if let Some(note) = &target.note {
                label.push_str(" - ");
                label.push_str(note);
            }
            storage_bytes += storage_bytes_hint(&label);
            *row = TargetRow {
                index,
                label,
                identity,
                note_rtl: text_reads_rtl(target.note.as_deref().unwrap_or_default(), rtl),
                ..TargetRow::default()
            };
        }
        storage_bytes
    }

    pub(super) fn fill(&mut self, items: NativeItems, config: &AppConfig) {
        let storage_bytes = self.rebuild(config);
        items.reset_with_capacity(self.rows.len(), storage_bytes);
        self.rows.retain(|row| items.add(&row.label).is_some());
    }

    pub(super) fn sync_statuses(
        &mut self,
        hwnd: HWND,
        rebuilt: bool,
        recovery: &MuteRecovery,
        status: impl Fn(usize, bool) -> &'static str,
    ) -> bool {
        let count = recovery.confirmed().len();
        if !rebuilt && count == 0 && self.muted_count == 0 {
            return false;
        }
        self.muted_count = count;
        let mut changed = false;
        for (index, row) in self.rows.iter_mut().enumerate() {
            let muted = recovery.is_confirmed(row.index);
            let row_changed = std::mem::replace(&mut row.muted, muted) != muted;
            if !row_changed && !rebuilt {
                continue;
            }
            changed |= row_changed;
            if row.described_mute != Some(muted)
                && let Some(service) = self
                    .properties
                    .get_or_init(super::win32::accessibility_properties)
            {
                let property = AccessibleText::row_description(index);
                if property.set(service, hwnd, status(row.index, muted)) {
                    row.described_mute = Some(muted);
                    property.notify(hwnd);
                }
            }
        }
        changed
    }

    pub(super) fn clear_descriptions(&mut self, hwnd: HWND) {
        if let Some(Some(service)) = self.properties.get() {
            for (index, row) in self.rows.iter_mut().enumerate() {
                if row.described_mute.take().is_some() {
                    AccessibleText::row_description(index).clear(service, hwnd);
                }
            }
        }
    }
}

impl AppWindow {
    pub(super) fn preview_target(&self, row: usize) -> Option<(&TargetRow, &TargetProcess)> {
        self.target_at_row(self.preview_source_row(row))
    }

    pub(super) fn target_at_row(&self, row: usize) -> Option<(&TargetRow, &TargetProcess)> {
        let row = self.target_list.rows.get(row)?;
        Some((row, self.config.targets.get(row.index)?))
    }
}

pub(super) fn target_row_height(target: &TargetProcess) -> i32 {
    if target.note.as_deref().unwrap_or_default().is_empty() {
        TARGET_PLAIN_ROW_HEIGHT
    } else {
        TARGET_NOTE_ROW_HEIGHT
    }
}

pub(super) fn target_status_text(
    target: &TargetProcess,
    muted: bool,
    strings: &'static Strings,
) -> &'static str {
    if muted {
        strings.target_muted()
    } else if !target.enabled {
        strings.target_excluded()
    } else {
        strings.target_ready()
    }
}

#[cfg(test)]
mod tests {
    use crate::fixtures::target;

    use super::*;
    use crate::i18n::Language;

    #[test]
    fn native_labels_keep_the_identity_and_follow_display_order() {
        use super::super::win32::{ChildClass, TestWindow};
        let _com = crate::windows_app::com::ComApartment::sta().unwrap();
        let parent = TestWindow::new([0; 4]);
        let items =
            NativeItems::List(parent.child(ChildClass::ListBox, Default::default(), [0; 4]));
        let mut list = TargetList::default();
        let mut config = AppConfig::default();
        let plain = "browser.exe";
        let pid_name = "browser.exe (PID 42)";
        use Language::{En, Ko};
        for (pid, note, enabled, language, label) in [
            (None, None, true, En, plain),
            (Some(42), None, true, En, pid_name),
            (None, Some("게임"), true, En, "browser.exe - 게임"),
            (
                Some(42),
                Some("main window"),
                true,
                En,
                "browser.exe (PID 42) - main window",
            ),
            (None, None, false, Ko, "[일시 중지] browser.exe"),
        ] {
            let item = TargetProcess {
                pid,
                note: note.map(Into::into),
                enabled,
                ..target(plain)
            };
            config.language = language;
            config.targets_mut().push(item);
            list.fill(items, &config);
            let identity = list.rows.last().unwrap().identity();
            assert_eq!(identity, if pid.is_some() { pid_name } else { plain });
            assert_eq!(
                String::from_utf16(&items.label(list.rows.len() - 1)).unwrap(),
                label
            );
        }
        assert_eq!(list.rows[0].identity(), "browser.exe");
        let last = list.rows.len() - 1;
        config.move_target_row(0, last).unwrap();
        list.fill(items, &config);
        assert_eq!(String::from_utf16(&items.label(last)).unwrap(), plain);
    }

    #[test]
    fn target_status_follows_confirmed_sessions_even_during_a_failed_restore() {
        let strings = Language::Ko.strings();
        let mut target = target("game.exe");

        target.managed_muted = true;
        for (enabled, muted, expected) in [
            (true, false, strings.target_ready()),
            (true, true, strings.target_muted()),
            (false, false, strings.target_excluded()),
            (false, true, strings.target_muted()),
        ] {
            target.enabled = enabled;
            assert_eq!(target_status_text(&target, muted, strings), expected);
        }
    }
}
