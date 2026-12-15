use std::ops::Range;

// 양쪽 끝에서 연속으로 일치하는 행을 제외한 한 구간만 교체
#[derive(Clone, Copy, Default)]
pub(super) struct RowChange {
    pub(super) before: usize,
    pub(super) first: usize,
    pub(super) suffix: usize,
}

impl RowChange {
    pub(super) fn between(
        before: usize,
        after: usize,
        same: impl Fn(usize, usize) -> bool,
    ) -> Option<Self> {
        let shared = before.min(after);
        let first = (0..shared).find(|&i| !same(i, i)).unwrap_or(shared);
        if before == after && first == shared {
            return None;
        }
        let suffix = (1..=shared - first)
            .take_while(|&i| same(before - i, after - i))
            .count();
        Some(Self {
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
