use super::{
    AppConfig, TargetProcess,
    targets::{TargetLookup, TargetMove, ordered_target_lookup},
};

macro_rules! merge_changed_fields {
    ($base:ident, $local:ident, $disk:ident; $($field:ident),+ $(,)?) => {
        $(if $base.$field != $local.$field { $disk.$field.clone_from(&$local.$field); })+
    };
}

pub(crate) fn merge_pending_config_changes(
    base: &AppConfig,
    local: &AppConfig,
    disk: &mut AppConfig,
    movement: Option<&TargetMove>,
) {
    if local == disk || (movement.is_none() && local == base) {
        return;
    }
    if disk == base {
        disk.clone_from(local);
        return;
    }
    merge_changed_fields!(base, local, disk; language, theme, window_position, window_size,
        polling_interval_ms, launch_on_startup, start_minimized, hide_to_tray_on_close);
    if local.targets != base.targets {
        disk.targets =
            merge_pending_target_changes(&base.targets, &local.targets, &disk.targets).into();
    }
    if base.custom_target_order && !local.custom_target_order {
        disk.clear_target_display_order();
        return;
    }
    if !disk.custom_target_order && (movement.is_none() || base.custom_target_order) {
        return;
    }
    let mut rows = disk.target_display_order();
    if disk.custom_target_order {
        // 파일에 아직 없는 등록은 앱에서 추가한 순서대로 뒤에 붙임
        rows.retain(|&i| disk.targets[i].display_order.is_some());
        rows.extend(local.target_display_order().into_iter().filter_map(|i| {
            let i = disk.targets.target_index(local.targets[i].identity())?;
            disk.targets[i].display_order.is_none().then_some(i)
        }));
    }
    let moved = movement.is_some_and(|m| m.reapply(&disk.targets, &mut rows));
    if disk.custom_target_order || moved {
        disk.set_target_display_order(rows);
    }
}

fn merge_pending_target_changes(
    base: &[TargetProcess],
    local: &[TargetProcess],
    disk: &[TargetProcess],
) -> Vec<TargetProcess> {
    let mut baseline = ordered_target_lookup(base);

    // 세 목록이 모두 등록 키 순이라 앞에서부터 합치면 중간 삽입이 필요 없음
    let mut external = disk.iter().peekable();
    let mut merged = Vec::with_capacity(disk.len().max(local.len()));
    for target in local {
        let key = target.identity();
        while let Some(row) = external.next_if(|row| row.identity() < key) {
            if baseline(row.identity()).is_none() {
                merged.push(row.clone());
            }
        }
        let base = baseline(key);
        match external.next_if(|row| row.identity() == key) {
            Some(saved) => {
                let mut row = saved.clone();
                if let Some(base) = base {
                    merge_changed_fields!(base, target, row; note, enabled, managed_muted);
                } else {
                    // 양쪽에서 새로 추가한 앱은 한쪽의 기본값이 다른 쪽의 편집을 덮지 않게 병합
                    if target.note.is_some() {
                        row.note.clone_from(&target.note);
                    }
                    row.enabled &= target.enabled;
                    row.managed_muted |= target.managed_muted;
                }
                merged.push(row);
            }
            None if base.is_none() => {
                merged.push(TargetProcess {
                    display_order: None,
                    ..target.clone()
                });
            }
            None => {}
        }
    }
    merged.extend(
        external
            .filter(|row| baseline(row.identity()).is_none())
            .cloned(),
    );
    merged
}

#[cfg(test)]
mod tests;
