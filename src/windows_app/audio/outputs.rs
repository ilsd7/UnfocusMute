use super::endpoints::{Endpoints, endpoint_index};
use super::{AppError, Result, keep_available};
use std::{
    cell::Cell,
    sync::{Arc, Weak},
};

pub(super) type EndpointSubscriptions = Vec<Weak<str>>;

struct Manager<T> {
    value: T,
    retry: Cell<bool>,
}

pub(super) struct RenderOutputs<T> {
    // 조회 실패를 장치 분리로 오인하지 않도록 세션 관리자를 열지 못한 장치도 목록에 남김
    rows: Vec<(Arc<str>, Option<Manager<T>>)>,
    retry: Cell<bool>,
    // 같은 장치를 다시 꽂아도 이전 연결의 세션을 구별하기 위한 번호
    generations: Endpoints<u64>,
    pub(super) incomplete: bool,
    pub(super) error: Option<AppError>,
}

impl<T> RenderOutputs<T> {
    pub(super) fn new() -> Self {
        Self {
            rows: Vec::new(),
            retry: Cell::new(false),
            generations: Vec::new(),
            incomplete: false,
            error: None,
        }
    }

    pub(super) fn needs_refresh(&self, subscribed: bool) -> bool {
        self.error.is_some() || (!self.rows.is_empty() && !subscribed) || self.retry.get()
    }

    pub(super) fn connected(&self) -> impl Iterator<Item = (&Arc<str>, &T)> {
        self.rows
            .iter()
            .filter_map(|(id, manager)| Some((id, &manager.as_ref()?.value)))
    }

    pub(super) fn unavailable(&self) -> impl Iterator<Item = &str> {
        self.rows
            .iter()
            .filter_map(|(id, manager)| manager.is_none().then_some(id.as_ref()))
    }

    pub(super) fn generation(&self, id: &str) -> u64 {
        endpoint_index(&self.generations, id).map_or(0, |i| self.generations[i].1)
    }

    pub(super) fn lost(&self, id: &str, generation: u64) -> bool {
        self.generation(id) > generation
            || (!self.incomplete && endpoint_index(&self.rows, id).is_err())
    }

    pub(super) fn disconnected(&mut self, id: &str) {
        if self.invalidate(id) {
            match endpoint_index(&self.generations, id) {
                Ok(i) => self.generations[i].1 += 1,
                Err(i) => self.generations.insert(i, (id.to_owned(), 1)),
            }
        }
    }

    pub(super) fn invalidate(&self, id: &str) -> bool {
        let Ok(i) = endpoint_index(&self.rows, id) else {
            return false;
        };
        self.retry.set(true);
        if let Some(manager) = &self.rows[i].1 {
            manager.retry.set(true);
        }
        true
    }

    pub(super) fn refresh<U>(
        &mut self,
        snapshot: Result<(Endpoints<U>, Option<AppError>)>,
        mut connect: impl FnMut(&U) -> Result<T>,
        new_worker: bool,
    ) -> Option<EndpointSubscriptions> {
        let (available, mut failure) = match snapshot {
            Ok(snapshot) => snapshot,
            Err(error) => {
                // 장치가 분리된 것인지 알 수 없으므로 기존 연결을 유지
                self.incomplete = true;
                self.error = Some(error);
                return None;
            }
        };
        self.incomplete = failure.is_some();
        let mut changed = self.retry.replace(false);
        self.rows.retain_mut(|(id, manager)| {
            let present = self.incomplete || endpoint_index(&available, id).is_ok();
            changed |= !present && manager.is_some();
            if present && manager.as_ref().is_some_and(|m| m.retry.get()) {
                *manager = None;
                // 구독 스레드에는 약한 참조만 전달. 같은 장치를 다시 꽂아도 이전 알림을 거르려면 새 Arc가 필요
                *id = Arc::from(id.as_ref());
            }
            present
        });
        for (id, source) in available {
            let i = endpoint_index(&self.rows, &id).unwrap_or_else(|i| {
                self.rows.insert(i, (Arc::from(id.as_str()), None));
                i
            });
            let (_, manager) = &mut self.rows[i];
            if manager.is_none()
                && let Some(value) = keep_available(connect(&source), &mut failure)
            {
                *manager = Some(Manager {
                    value,
                    retry: Cell::new(false),
                });
                changed = true;
            }
        }
        self.error = failure;
        if !changed && !new_worker {
            return None;
        }
        let current: Vec<_> = self.connected().map(|(id, _)| Arc::downgrade(id)).collect();
        (!new_worker || !current.is_empty()).then_some(current)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows_app::error::{AppError, Context};
    use windows::Win32::Media::Audio::AUDCLNT_E_DEVICE_INVALIDATED;

    impl RenderOutputs<u8> {
        fn scan(
            &mut self,
            ids: &[&str],
            partial: bool,
            open: impl FnMut(&str) -> Result<u8>,
        ) -> bool {
            self.updates(ids, partial, false, open).is_some()
        }

        fn updates(
            &mut self,
            ids: &[&str],
            partial: bool,
            new_worker: bool,
            mut open: impl FnMut(&str) -> Result<u8>,
        ) -> Option<EndpointSubscriptions> {
            let devices = ids.iter().map(|&id| (id.to_owned(), id)).collect();
            let failure = partial.then(|| AppError::from("partial enumeration"));
            self.refresh(Ok((devices, failure)), |id| open(id), new_worker)
        }

        fn bindings(&self) -> Vec<(&str, u8)> {
            self.connected()
                .map(|(id, &value)| (id.as_ref(), value))
                .collect()
        }
    }

    #[test]
    fn only_added_or_failed_outputs_are_connected() {
        let mut outputs = RenderOutputs::new();
        assert!(outputs.scan(&["a", "b"], false, |id| Ok(if id == "a" { 1 } else { 2 })));
        assert!(!outputs.scan(&["a", "b"], false, |_| panic!("unchanged output")));
        let reject = |id: &str| {
            assert_eq!(id, "c");
            Err(AppError::from("unavailable"))
        };
        assert!(!outputs.scan(&["b", "c"], true, reject));
        assert_eq!(outputs.bindings(), [("a", 1), ("b", 2)]);
        assert!(outputs.unavailable().eq(["c"]));
        assert!(!outputs.lost("a", 0));
        assert!(outputs.scan(&["b", "c"], false, reject));
        assert!(outputs.lost("a", 0));
        assert!(outputs.scan(&["b", "c"], false, |id| {
            assert_eq!(id, "c");
            Ok(3)
        }));
        assert_eq!(outputs.bindings(), [("b", 2), ("c", 3)]);
    }

    #[test]
    fn a_failed_manager_keeps_its_hresult_and_other_outputs_can_connect() {
        let mut outputs = RenderOutputs::new();
        let connect = |id: &str| {
            if id != "a" {
                return Ok(1);
            }
            Err(windows::core::Error::from_hresult(
                AUDCLNT_E_DEVICE_INVALIDATED,
            ))
            .context("IMMDevice::Activate(IAudioSessionManager2)")
        };
        assert!(outputs.scan(&["a", "b"], false, connect));
        let detail = outputs.error.as_ref().unwrap().to_string();
        assert!(
            detail.contains("IMMDevice::Activate") && detail.contains("88890004"),
            "{detail}"
        );
        assert_eq!(outputs.bindings(), [("b", 1)]);
        assert!(outputs.scan(&["a", "b"], false, |_| Ok(2)));
        assert_eq!(outputs.bindings(), [("a", 2), ("b", 1)]);
    }

    #[test]
    fn subscriptions_follow_connections_across_failures_and_reconnects() {
        let mut outputs = RenderOutputs::new();
        let first = outputs
            .updates(&["a", "b"], false, true, |_| Ok(1))
            .unwrap();
        let [old_a, old_b] = first.try_into().unwrap();
        assert_eq!(old_a.upgrade().as_deref(), Some("a"));
        assert_eq!(old_b.upgrade().as_deref(), Some("b"));
        let changed = outputs
            .updates(&["b", "c"], false, false, |_| Ok(3))
            .unwrap();
        let [still_b, old_c] = changed.try_into().unwrap();
        assert!(still_b.ptr_eq(&old_b));
        assert_eq!(old_c.upgrade().as_deref(), Some("c"));
        assert!(old_a.upgrade().is_none());
        let restarted = outputs
            .updates(&["c"], true, true, |_| unreachable!())
            .unwrap();
        let [b, c] = restarted.try_into().unwrap();
        assert!(b.ptr_eq(&old_b) && c.ptr_eq(&old_c));

        outputs.disconnected("b");
        outputs.disconnected("unknown");
        assert!(outputs.lost("b", 0));
        assert_eq!(outputs.generation("unknown"), 0);
        assert!(
            outputs
                .refresh::<()>(
                    Err(AppError::from("census failed")),
                    |_| unreachable!(),
                    false
                )
                .is_none()
        );
        assert!(old_b.upgrade().is_some() && outputs.needs_refresh(true));
        let reconnected = outputs
            .updates(&["b", "c"], false, false, |id| {
                assert_eq!(id, "b");
                Ok(2)
            })
            .unwrap();
        assert!(old_b.upgrade().is_none() && old_c.upgrade().is_some());
        let [new_b, still_c] = reconnected.try_into().unwrap();
        assert_eq!(new_b.upgrade().as_deref(), Some("b"));
        assert!(still_c.ptr_eq(&old_c));
        assert_eq!(outputs.bindings(), [("b", 2), ("c", 3)]);
        assert!(!outputs.lost("b", 1) && !outputs.needs_refresh(true));
        assert!(
            outputs
                .updates(&[], false, false, |_| unreachable!())
                .unwrap()
                .is_empty()
        );
        assert!(
            outputs
                .updates(&[], false, true, |_| unreachable!())
                .is_none()
        );
    }
}
