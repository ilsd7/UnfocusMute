use super::super::RowChange;
use super::super::win32::{self, AccessibleText, NativeItems, storage_bytes_hint, text_reads_rtl};
use super::apps::{AppCatalog, AppInfo};
use crate::config::{AppConfig, TargetProcess};
use crate::i18n::{Language, Strings};
use crate::windows_app::audio::MuteRecovery;
use std::cell::OnceCell;
use std::rc::Rc;
use std::sync::Arc;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::IAccPropServices;

pub(in super::super) const TARGET_PLAIN_ROW_HEIGHT: i32 = 44;
pub(in super::super) const TARGET_NOTE_ROW_HEIGHT: i32 = 52;

#[derive(Default)]
pub(in super::super) struct TargetList {
    pub(super) apps: AppCatalog,
    pub(in super::super) hwnd: HWND,
    pub(in super::super) empty_title: HWND,
    pub(in super::super) rows: Vec<TargetRow>,
    pub(in super::super) deferred: bool,
    // 화면에 대응하는 등록 집합을 공유. 외부 설정을 병합할 때도 이전 선택은 이 기준으로 찾음
    pub(in super::super) targets: Rc<Vec<TargetProcess>>,
    pub(in super::super) drag: Option<super::drag::TargetDrag>,
    pub(in super::super) view: Rc<super::Viewport>,
    pub(in super::super) confirmed: Vec<usize>,
    pub(in super::super) status_width: i32,
    pub(in super::super) retry_row_heights: bool,
    properties: OnceCell<Option<IAccPropServices>>,
    language: Language,
}

pub(in super::super) struct TargetRow {
    pub(super) app: Option<Arc<AppInfo>>,
    pub(super) app_rtl: bool,
    pub(in super::super) index: usize,
    pub(super) alignment: super::paint::RowAlignment,
    pid_label: Option<Box<str>>,
    pub(in super::super) requested_height: i32,
    pub(in super::super) muted: bool,
    pub(in super::super) note_rtl: bool,
    // 스크린 리더에 마지막으로 반영한 음소거 상태
    described_mute: Option<bool>,
}

impl TargetRow {
    fn new(target: &TargetProcess, index: usize, rtl: bool, app: Option<&Arc<AppInfo>>) -> Self {
        let pid_label = target.pid.map(|_| {
            let mut label = String::with_capacity(target.name.len() + 17);
            target.push_identity_into(&mut label);
            label.into_boxed_str()
        });
        let rtl = |s: &str| text_reads_rtl(s, rtl);
        Self {
            app_rtl: app.and_then(|a| a.name.as_deref()).is_some_and(rtl),
            app: app.cloned(),
            index,
            alignment: Default::default(),
            pid_label,
            requested_height: 0,
            muted: false,
            described_mute: None,
            note_rtl: target.note.as_deref().is_some_and(rtl),
        }
    }

    pub(super) fn app_name(&self) -> Option<&str> {
        self.app.as_ref()?.name.as_deref()
    }

    pub(super) fn status(&self, target: &TargetProcess, strings: &'static Strings) -> &'static str {
        if self.muted {
            strings.target_muted()
        } else if target.enabled {
            strings.target_ready()
        } else {
            strings.target_excluded()
        }
    }

    pub(super) fn label<'a>(&'a self, target: &'a TargetProcess) -> &'a str {
        self.pid_label.as_deref().unwrap_or(&target.name)
    }
}

impl TargetList {
    fn rebuild(&mut self, config: &AppConfig) -> RowChange {
        if !Rc::ptr_eq(&self.targets, &config.targets) {
            self.apps.sync_targets(&self.targets, &config.targets);
        }
        let targets = &config.targets;
        let count = targets.len();
        let (order, _) = config.file_order();
        let index = |i: usize| order.get(i).copied().unwrap_or(i);
        let before = self.rows.len();
        // 복구용 상태가 변해도 표시되는 값이 같으면 기존 행을 유지
        let change = RowChange::between(before, count, |old, new| {
            let row = &self.rows[old];
            let prev = &self.targets[row.index];
            let j = index(new);
            let next = &targets[j];
            self.language == config.language
                && prev.identity() == next.identity()
                && prev.enabled == next.enabled
                && prev.note == next.note
                && row.app.as_ref().map(Arc::as_ptr) == self.apps.get(j).map(Arc::as_ptr)
        })
        .unwrap_or(RowChange {
            before,
            first: before,
            suffix: 0,
        });
        // 접근성 설명은 앱이 아니라 목록의 행 번호에 연결됨
        let mut invalid = change.removed();
        if before != count {
            invalid.end = before;
        }
        self.clear_descriptions(invalid);
        self.language = config.language;
        self.targets.clone_from(&config.targets);
        let rtl = self.language.is_rtl();
        let added = change.inserted(count).map(|i| {
            let index = index(i);
            TargetRow::new(&targets[index], index, rtl, self.apps.get(index))
        });
        self.rows.splice(change.removed(), added);
        // 표시 순서가 같아도 정렬된 설정 목록에서의 위치는 달라질 수 있음
        for (i, row) in self.rows.iter_mut().enumerate() {
            row.index = index(i);
        }
        change
    }

    pub(in super::super) fn fill(&mut self, config: &AppConfig) -> std::ops::Range<usize> {
        let items = NativeItems::List(self.hwnd);
        let change = self.rebuild(config);
        let paused = self.language.strings().target_paused_prefix();
        let targets = &config.targets;
        let mut label = String::new();
        let mut add = |row: &TargetRow, at| {
            let target = &targets[row.index];
            let identity = row.label(target);
            if target.enabled && target.note.is_none() && row.app_name().is_none() {
                return items.insert(at, identity);
            }
            label.clear();
            if !target.enabled {
                label.push_str(paused);
            }
            label.push_str(identity);
            for part in row.app_name().into_iter().chain(target.note.as_deref()) {
                label.push_str(" - ");
                label.push_str(part);
            }
            items.insert(at, &label)
        };
        let count = self.rows.len();
        if items.patch(change, count, |i, at| add(&self.rows[i], at) == Some(i)) {
            return change.inserted(count);
        }
        self.clear_descriptions(0..count);
        let bytes = self
            .rows
            .iter()
            .map(|row| storage_bytes_hint(row.label(&targets[row.index])))
            .sum();
        items.reset_with_capacity(count, bytes);
        self.rows.retain_mut(|row| {
            row.requested_height = 0;
            add(row, None).is_some()
        });
        0..self.rows.len()
    }

    pub(in super::super) fn sync_statuses(
        &mut self,
        rebuilt: bool,
        recovery: &MuteRecovery,
    ) -> bool {
        if !rebuilt && self.confirmed == recovery.confirmed() {
            return false;
        }
        recovery.confirmed().clone_into(&mut self.confirmed);
        let strings = self.language.strings();
        let mut changed = false;
        for (index, row) in self.rows.iter_mut().enumerate() {
            let muted = recovery.is_confirmed(row.index);
            let row_changed = std::mem::replace(&mut row.muted, muted) != muted;
            if !row_changed && !rebuilt {
                continue;
            }
            changed |= row_changed;
            if row.described_mute != Some(muted)
                && let Some(service) = self.properties.get_or_init(win32::accessibility_properties)
            {
                let property = AccessibleText::row_description(index);
                let status = row.status(&self.targets[row.index], strings);
                if property.set(service, self.hwnd, status) {
                    row.described_mute = Some(muted);
                    property.notify(self.hwnd);
                }
            }
        }
        changed
    }

    pub(in super::super) fn clear_descriptions(&mut self, rows: std::ops::Range<usize>) {
        if let Some(Some(service)) = self.properties.get() {
            for index in rows {
                if self.rows[index].described_mute.take().is_some() {
                    AccessibleText::row_description(index).clear(service, self.hwnd);
                }
            }
        }
    }

    pub(super) fn preview(&self, row: usize) -> Option<(&TargetRow, &TargetProcess)> {
        let source = self.drag.map_or(row, |drag| drag.source_at(row));
        let row = self.rows.get(source)?;
        Some((row, &self.targets[row.index]))
    }
}

#[cfg(test)]
mod tests {
    use crate::fixtures::target;

    use super::*;

    #[test]
    fn native_labels_keep_the_identity_and_follow_display_order() {
        use win32::TestWindow;
        let _com = crate::windows_app::com::ComApartment::sta().unwrap();
        let parent = TestWindow::new([0; 4]);
        let hwnd = parent.child(win32::LIST, Default::default(), [0; 4]);
        let items = NativeItems::List(hwnd);
        let mut list = TargetList {
            hwnd,
            ..Default::default()
        };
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
            list.fill(&config);
            let (row, t) = list.preview(list.rows.len() - 1).unwrap();
            let identity = row.label(t);
            assert_eq!(identity, if pid.is_some() { pid_name } else { plain });
            assert_eq!(
                String::from_utf16(&items.label(list.rows.len() - 1)).unwrap(),
                label
            );
        }
        assert_eq!(list.rows[0].label(&config.targets[0]), "browser.exe");
        let last = list.rows.len() - 1;
        config.move_target_row(0, last).unwrap();
        list.fill(&config);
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
            let mut row = TargetRow::new(&target, 0, false, None);
            row.muted = muted;
            assert_eq!(row.status(&target, strings), expected);
        }
    }
}
