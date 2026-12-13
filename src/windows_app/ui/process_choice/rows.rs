use super::super::RowChange;
use super::{ProcessChoice, search_terms};
use crate::{
    config::{lowercase_if_needed, needs_lowercase, trim_input_padding_start},
    windows_app::process::ProcessInfo,
};
use std::ops::Range;

#[derive(Default)]
pub(in super::super) struct ProcessRows {
    text: String,
    rows: Vec<Row>,
    visible: Vec<usize>,
    by_pid: bool,
}

struct Row {
    start: usize,
    // 이름 한 개는 32,768 UTF-16 단위, 번역 문구는 64KiB 이내. 전체 버퍼의 위치만 usize
    name_bytes: u32,
    label_bytes: u32,
    pid_or_count: usize,
}

impl ProcessRows {
    pub(in super::super) fn from_processes(
        processes: &[ProcessInfo],
        by_pid: bool,
        count_template: &str,
    ) -> Self {
        // 입력은 파일명과 PID 순이므로 같은 파일명의 프로세스는 연달아 나옴
        let groups = processes.chunk_by(|a, b| !by_pid && a.name == b.name);
        let entries = groups.map(|group| {
            let first = &group[0];
            let value = if by_pid {
                first.pid as usize
            } else {
                group.len()
            };
            (first.name.as_str(), value)
        });
        Self::collect_rows(entries, (!by_pid).then_some(count_template))
    }

    pub(in super::super) fn total(&self) -> usize {
        self.rows.len()
    }

    pub(in super::super) fn choice(&self, index: usize) -> ProcessChoice<'_> {
        Row::choice(&self.rows, &self.text, self.by_pid, index)
    }

    pub(in super::super) fn name_range(&self, name: &str) -> Range<usize> {
        let start = self.rows.partition_point(|row| row.name(&self.text) < name);
        let len = self.rows[start..].partition_point(|row| row.name(&self.text) == name);
        start..start + len
    }

    pub(in super::super) fn completion(&self, query: &str) -> Option<&str> {
        let query = trim_input_padding_start(query);
        if query.is_empty() {
            return None;
        }
        let prefix = lowercase_if_needed(query);
        let row = self
            .visible
            .partition_point(|&i| self.rows[i].name(&self.text) < prefix.as_ref());
        let name = self.at(row)?.name;
        let suffix = name.strip_prefix(prefix.as_ref())?;
        (!suffix.is_empty() && super::can_draw_suffix(name)).then_some(suffix)
    }

    fn collect_rows<'a>(
        entries: impl Iterator<Item = (&'a str, usize)>,
        template: Option<&str>,
    ) -> Self {
        let by_pid = template.is_none();
        let fold_count_label = template.is_some_and(needs_lowercase);
        let count_format = template.and_then(|s| s.split_once("{count}"));
        let (min, max) = entries.size_hint();
        // PID 모드에서는 그룹당 프로세스가 하나라 상한이 곧 행 수
        let capacity = if by_pid { max.unwrap_or(min) } else { min };
        let mut text = String::new();
        let mut rows = Vec::with_capacity(capacity);
        for (name, pid_or_count) in entries {
            let start = text.len();
            text.push_str(name);
            let name_end = text.len();
            if by_pid {
                crate::config::push_pid_suffix(&mut text, pid_or_count as u32);
            } else if pid_or_count > 1 {
                text.push_str(" (");
                crate::i18n::append_count(&mut text, count_format, pid_or_count);
                text.push(')');
            }
            let label_end = text.len();
            if fold_count_label && pid_or_count > 1 {
                let suffix = lowercase_if_needed(&text[name_end..]).into_owned();
                text.push_str(name);
                text.push_str(&suffix);
            }
            rows.push(Row {
                start,
                name_bytes: u32::try_from(name.len()).expect("process filename length"),
                label_bytes: u32::try_from(label_end - start).expect("process label length"),
                pid_or_count,
            });
        }
        Self {
            text,
            visible: Vec::with_capacity(rows.len()),
            rows,
            by_pid,
        }
    }
    pub(in super::super) fn len(&self) -> usize {
        self.visible.len()
    }

    pub(in super::super) fn is_empty(&self) -> bool {
        self.visible.is_empty()
    }

    pub(in super::super) fn matching(
        &self,
    ) -> impl ExactSizeIterator<Item = ProcessChoice<'_>> + DoubleEndedIterator + Clone {
        self.visible.iter().map(|&i| self.choice(i))
    }

    pub(in super::super) fn at(&self, row: usize) -> Option<ProcessChoice<'_>> {
        Some(self.choice(*self.visible.get(row)?))
    }

    pub(in super::super) fn visible_index(&self, choice: ProcessChoice<'_>) -> Option<usize> {
        let key = choice.identity();
        let row = self
            .visible
            .partition_point(|&i| self.choice(i).identity() < key);
        (self.at(row)?.identity() == key).then_some(row)
    }

    pub(in super::super) fn changed_from(&self, old: &Self) -> Option<RowChange> {
        RowChange::between(old.matching(), &mut self.matching().peekable())
    }

    pub(in super::super) fn filter(&mut self, query: &str, exact_name: bool) -> Option<RowChange> {
        let (candidates, terms) = if exact_name {
            (self.name_range(query), Vec::new())
        } else {
            (0..self.total(), search_terms(query, self.by_pid))
        };
        if !exact_name && terms.is_empty() && self.visible.len() == self.total() {
            return None;
        }
        let mut matches = candidates
            .filter(|&i| {
                terms.is_empty()
                    || Row::choice(&self.rows, &self.text, self.by_pid, i).matches_search(&terms)
            })
            .peekable();
        let change = RowChange::between(self.visible.iter().copied(), &mut matches)?;
        self.visible.truncate(change.first);
        self.visible.extend(matches);
        Some(change)
    }
}

impl Row {
    fn name<'a>(&self, text: &'a str) -> &'a str {
        &text[self.start..self.start + self.name_bytes as usize]
    }

    fn choice<'a>(rows: &[Self], text: &'a str, by_pid: bool, index: usize) -> ProcessChoice<'a> {
        let row = &rows[index];
        let end = rows.get(index + 1).map_or(text.len(), |next| next.start);
        let name = row.name(text);
        let label_end = row.start + row.label_bytes as usize;
        let label = &text[row.start..label_end];
        // 파일명 뒤의 개수 문구가 소문자로 바뀌는 경우에만 행 끝에 검색용 사본을 보관
        let searchable = if by_pid {
            name
        } else if label_end == end {
            label
        } else {
            &text[label_end..end]
        };
        ProcessChoice {
            name,
            label,
            searchable,
            pid: by_pid.then_some(row.pid_or_count as u32),
            count: if by_pid { 1 } else { row.pid_or_count },
        }
    }
}

#[cfg(test)]
impl ProcessRows {
    pub(in super::super) fn pids<'a>(rows: impl IntoIterator<Item = (&'a str, u32)>) -> Self {
        Self::collect_rows(
            rows.into_iter().map(|(name, pid)| (name, pid as usize)),
            None,
        )
        .show_all()
    }

    pub(in super::super) fn names<'a>(
        rows: impl IntoIterator<Item = (&'a str, usize)>,
        count_template: &str,
    ) -> Self {
        Self::collect_rows(rows.into_iter(), Some(count_template)).show_all()
    }

    fn show_all(mut self) -> Self {
        self.filter("", false);
        self
    }
}
