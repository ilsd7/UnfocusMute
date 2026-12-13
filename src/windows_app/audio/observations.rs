use super::SessionControl;

#[derive(Default)]
pub(super) enum Observation {
    #[default]
    Seen,
    Live,
    Replacement(SessionControl, bool),
}

// 대개 이전과 같은 세션을 다시 조회하므로 정렬된 키만 재사용
// COM 핸들과 관찰 결과는 다음 조회 전에 해제
#[derive(Default)]
pub(super) struct Observations(Vec<(usize, Option<Observation>)>);

impl Observations {
    fn index(&self, token: usize) -> Result<usize, usize> {
        self.0.binary_search_by_key(&token, |row| row.0)
    }

    pub(super) fn contains(&self, token: usize) -> bool {
        self.index(token).is_ok_and(|i| self.0[i].1.is_some())
    }

    pub(super) fn record(&mut self, token: usize) -> &mut Observation {
        let i = self.index(token).unwrap_or_else(|i| {
            self.0.insert(i, (token, None));
            i
        });
        self.0[i].1.get_or_insert_default()
    }

    pub(super) fn take(&mut self, token: usize) -> Observation {
        self.index(token)
            .ok()
            .and_then(|i| self.0[i].1.as_mut())
            .map(std::mem::take)
            .unwrap_or_default()
    }

    pub(super) fn reset(&mut self) {
        self.0.retain_mut(|row| row.1.take().is_some());
    }
}
