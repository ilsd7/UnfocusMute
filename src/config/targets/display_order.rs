use super::{AppConfig, TargetId, TargetLookup, TargetProcess};
use std::num::NonZeroU32;

// 설정 파일 크기 제한상 등록 순번은 u32로 충분
const _: () = assert!(crate::config::MAX_CONFIG_FILE_BYTES < u32::MAX as u64);

pub(crate) struct TargetMove {
    pub(crate) target: TargetId,
    crossed: Vec<TargetId>,
    down: bool,
}

impl TargetMove {
    pub(in crate::config) fn reapply(&self, targets: &[TargetProcess], rows: &mut [usize]) -> bool {
        self.place(targets, rows, self.down)
    }

    fn place(&self, targets: &[TargetProcess], rows: &mut [usize], down: bool) -> bool {
        let Some(moved) = targets.target_index(self.target.key()) else {
            return false;
        };
        let mut position = vec![0; rows.len()];
        for (row, &index) in rows.iter().enumerate() {
            position[index] = row;
        }
        let crossed = self
            .crossed
            .iter()
            .filter_map(|id| targets.target_index(id.key()).map(|i| position[i]));
        let from = position[moved];
        // 외부에서 지운 행은 건너뛰고 실제로 지나온 행들만 기준으로 삼음
        let to = if down { crossed.max() } else { crossed.min() };
        let Some(to) = to.filter(|&to| (down && from < to) || (!down && to < from)) else {
            return false;
        };
        move_row(rows, from, to);
        true
    }

    pub(crate) fn roll_back(&self, local: &mut AppConfig, saved: &AppConfig) {
        if !saved.custom_target_order {
            local.clear_target_display_order();
            return;
        }
        let mut rows = local.target_display_order();
        self.place(&local.targets, &mut rows, !self.down);
        // 저장 후 추가한 앱들은 파일에 순서가 없으므로 옮기기 전 순서를 유지
        let mut restored = vec![false; rows.len()];
        let mut order = Vec::with_capacity(rows.len());
        for i in saved.target_display_order() {
            let target = &saved.targets[i];
            if target.display_order.is_some()
                && let Some(i) = local.targets.target_index(target.identity())
            {
                restored[i] = true;
                order.push(i);
            }
        }
        order.extend(rows.into_iter().filter(|&i| !restored[i]));
        local.set_target_display_order(order);
    }
}

fn move_row(rows: &mut [usize], from: usize, to: usize) {
    if from < to {
        rows[from..=to].rotate_left(1);
    } else {
        rows[to..=from].rotate_right(1);
    }
}

impl AppConfig {
    /// 설정에서 행이 제거되거나 합쳐졌다면 다음 로드 때 순번도 달라짐
    pub(crate) fn file_order(&self) -> (Vec<usize>, bool) {
        if !self.custom_target_order {
            return (
                Vec::new(),
                self.targets.iter().all(|t| t.display_order.is_none()),
            );
        }
        // 일반적인 1..=N 순번은 한 번에 뒤집음. 누락이나 중복이 있으면 등록 키 순으로 동률 해소
        let mut rows = vec![usize::MAX; self.targets.len()];
        for (i, t) in self.targets.iter().enumerate() {
            let rank = t.display_order_key() as usize;
            if rank >= rows.len() || rows[rank] != usize::MAX {
                rows.iter_mut().enumerate().for_each(|(i, r)| *r = i);
                rows.sort_unstable_by_key(|&i| (self.targets[i].display_order_key(), i));
                return (rows, false);
            }
            rows[rank] = i;
        }
        (rows, true)
    }

    pub(crate) fn target_display_order(&self) -> Vec<usize> {
        if self.custom_target_order {
            self.file_order().0
        } else {
            (0..self.targets.len()).collect()
        }
    }

    pub(crate) fn move_target_row(
        &mut self,
        source: usize,
        destination: usize,
    ) -> Option<TargetMove> {
        self.move_in_display_order(self.target_display_order(), source, destination)
    }

    pub(crate) fn step_target(
        &mut self,
        identity: (&str, Option<u32>),
        down: bool,
    ) -> Option<TargetMove> {
        let index = self.targets.target_index(identity)?;
        let rows = self.target_display_order();
        let source = rows.iter().position(|&i| i == index)?;
        let destination = if down {
            source + 1
        } else {
            source.checked_sub(1)?
        };
        self.move_in_display_order(rows, source, destination)
    }

    fn move_in_display_order(
        &mut self,
        mut rows: Vec<usize>,
        source: usize,
        destination: usize,
    ) -> Option<TargetMove> {
        if source.max(destination) >= rows.len() || source == destination {
            return None;
        }
        let down = destination > source;
        let crossed = if down {
            &rows[source + 1..=destination]
        } else {
            &rows[destination..source]
        };
        let identity = |&i: &usize| self.targets[i].owned_identity();
        let movement = TargetMove {
            target: identity(&rows[source]),
            crossed: crossed.iter().map(identity).collect(),
            down,
        };
        move_row(&mut rows, source, destination);
        self.set_target_display_order(rows);
        Some(movement)
    }

    pub(in crate::config) fn set_target_display_order(
        &mut self,
        rows: impl IntoIterator<Item = usize>,
    ) {
        self.custom_target_order = true;
        let targets = self.targets_mut();
        for (rank, index) in rows.into_iter().enumerate() {
            targets[index].display_order = NonZeroU32::new(rank as u32 + 1);
        }
    }

    pub(in crate::config) fn clear_target_display_order(&mut self) {
        self.custom_target_order = false;
        for target in self.targets_mut() {
            target.display_order = None;
        }
    }

    pub(super) fn next_display_rank(&self) -> Option<NonZeroU32> {
        self.custom_target_order.then(|| {
            self.targets
                .iter()
                .filter_map(|row| row.display_order)
                .max()
                .map_or(NonZeroU32::MIN, |rank| rank.saturating_add(1))
        })
    }
}
