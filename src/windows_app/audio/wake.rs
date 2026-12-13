use std::sync::{
    RwLock,
    atomic::{AtomicU8, Ordering},
};

type PostChange = Box<dyn Fn() -> bool + Send + Sync>;

/// 알림을 받고 나서도 전면 창이 바뀔 수 있으니 음소거 여부는 UI 스레드에서 판단
pub(super) struct AudioWake {
    delivery: AtomicU8,
    post: RwLock<Option<PostChange>>,
}

impl AudioWake {
    const QUIET: u8 = 0;
    const CHANGED: u8 = 1;
    const POSTED: u8 = 2;

    pub(super) fn new(post: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self {
            delivery: AtomicU8::new(Self::QUIET),
            post: RwLock::new(Some(Box::new(post))),
        }
    }

    pub(super) fn notify(&self) {
        if self.delivery.swap(Self::POSTED, Ordering::AcqRel) == Self::POSTED {
            return;
        }
        let sent = self
            .post
            .try_read()
            .is_ok_and(|post| post.as_ref().is_some_and(|send| send()));
        if !sent {
            // 알림을 보내는 사이 UI가 이미 처리한 변경은 다시 대기 상태로 돌리지 않음
            let _ = self.delivery.compare_exchange(
                Self::POSTED,
                Self::CHANGED,
                Ordering::Release,
                Ordering::Relaxed,
            );
        }
    }

    pub(super) fn take(&self) -> bool {
        self.delivery.load(Ordering::Acquire) != Self::QUIET
            && self.delivery.swap(Self::QUIET, Ordering::AcqRel) != Self::QUIET
    }

    pub(super) fn disconnect(&self) {
        // 창 핸들이 다른 창에 재사용되기 전에 진행 중인 PostMessage가 끝나야 함
        self.post
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, atomic::AtomicUsize};

    #[test]
    fn failed_post_can_be_consumed_by_timer_or_retried_by_callback() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let wake = AudioWake::new({
            let attempts = attempts.clone();
            move || attempts.fetch_add(1, Ordering::Relaxed) >= 2
        });
        wake.notify();
        assert!(wake.take());
        wake.notify();
        wake.notify();
        wake.notify();
        assert_eq!(attempts.load(Ordering::Relaxed), 3);
        assert!(wake.take());
        assert!(!wake.take());
    }

    #[test]
    fn taking_a_notification_while_posting_does_not_leave_a_stale_change() {
        use std::sync::Barrier;
        let rendezvous = Arc::new(Barrier::new(2));
        let wake = AudioWake::new({
            let rendezvous = rendezvous.clone();
            move || {
                rendezvous.wait();
                rendezvous.wait();
                false
            }
        });
        let changed = std::thread::scope(|threads| {
            threads.spawn(|| wake.notify());
            rendezvous.wait();
            let changed = wake.take();
            rendezvous.wait();
            changed
        });
        assert!(changed && !wake.take());
    }
}
