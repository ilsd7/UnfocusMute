use std::{iter::Peekable, ops::Range};

// 양쪽 끝에서 연속으로 일치하는 행을 제외한 한 구간만 교체
#[derive(Clone, Copy, Default)]
pub(super) struct RowChange {
    pub(super) before: usize,
    pub(super) first: usize,
    pub(super) suffix: usize,
}

impl RowChange {
    pub(super) fn between<T: Clone + PartialEq, I: DoubleEndedIterator<Item = T> + Clone>(
        old: impl ExactSizeIterator<Item = T> + DoubleEndedIterator,
        new: &mut Peekable<I>,
    ) -> Option<RowChange> {
        let before = old.len();
        let mut old = old.peekable();
        while old.peek().is_some_and(|row| new.next_if_eq(row).is_some()) {
            old.next();
        }
        if old.len() == 0 && new.peek().is_none() {
            return None;
        }
        let first = before - old.len();
        let suffix = old
            .rev()
            .zip(new.clone().rev())
            .take_while(|(a, b)| a == b)
            .count();
        Some(RowChange {
            before,
            first,
            suffix,
        })
    }

    pub(super) fn removed(self) -> Range<usize> {
        self.first..self.before - self.suffix
    }

    pub(super) fn inserted(self, after: usize) -> Range<usize> {
        self.first..after - self.suffix
    }
}
