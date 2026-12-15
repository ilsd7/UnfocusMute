use super::endpoints::{device_enumerator, session_manager};
use super::outputs::EndpointSubscriptions;
use super::session::{
    SessionControl, SessionRecord, SessionVisit, SessionVisitor, session_snapshot,
};
use super::wake::{AudioEvents, AudioWake};
use crate::windows_app::com::ComApartment;
use std::cell::{RefCell, RefMut};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::{thread, time::Duration};
use windows::Win32::Media::Audio::{
    IAudioSessionControl, IAudioSessionManager2, IAudioSessionNotification,
    IAudioSessionNotification_Impl, IMMDeviceEnumerator,
};
use windows::Win32::System::Com::COINIT_MULTITHREADED;
use windows::core::{AgileReference, ComObject, PCWSTR, Ref, implement};

#[implement(IAudioSessionNotification)]
struct SessionCreated {
    wake: Weak<AudioWake>,
    source: Weak<str>,
}

#[allow(non_snake_case)]
impl IAudioSessionNotification_Impl for SessionCreated_Impl {
    fn OnSessionCreated(&self, session: Ref<IAudioSessionControl>) -> windows::core::Result<()> {
        if self.source.strong_count() > 0
            && let Some(wake) = self.wake.upgrade()
        {
            if let Some(session) = session.as_ref()
                && let Ok(reference) = AgileReference::new(session)
            {
                wake.session_created(Creation {
                    source: self.source.clone(),
                    session: reference,
                });
            } else {
                wake.notify();
            }
        }
        Ok(())
    }
}

/// 세션 생성 알림은 MTA 스레드에서 구독해야 받을 수 있음
pub(super) struct SessionNotifications {
    updates: Weak<SubscriptionUpdates>,
    pending: RefCell<Vec<(Weak<str>, SessionRecord)>>,
}

pub(super) struct Creation {
    source: Weak<str>,
    session: AgileReference<IAudioSessionControl>,
}

fn pending_session(
    pending: &[(Weak<str>, SessionRecord)],
    control: &SessionControl,
    output: impl Fn(&Weak<str>) -> bool,
) -> Option<usize> {
    let same = SessionRecord::matching(control);
    pending
        .iter()
        .position(|(source, s)| s.control.pid == control.pid && output(source) && same(s))
}

impl SessionNotifications {
    fn new(updates: &Arc<SubscriptionUpdates>) -> Self {
        Self {
            updates: Arc::downgrade(updates),
            pending: RefCell::default(),
        }
    }

    pub(super) fn start(wake: &Arc<AudioWake>) -> Option<Self> {
        let updates = Arc::default();
        let events = Self::new(&updates);
        let wake = Arc::downgrade(wake);
        thread::Builder::new()
            .name("audio-session-events".into())
            .spawn(move || listen(wake, &updates, Duration::from_secs(3), connect))
            .ok()?;
        Some(events)
    }

    pub(super) fn subscribe(&self, current: EndpointSubscriptions) -> bool {
        self.updates.upgrade().is_some_and(|updates| {
            updates.send(Update::Devices(current));
            true
        })
    }

    // 세션 생성 알림이 목록보다 먼저 올 수 있어 목록에 나타날 때까지 참조를 보관
    fn pending(&self, events: &AudioEvents) -> RefMut<'_, Vec<(Weak<str>, SessionRecord)>> {
        let mut pending = self.pending.borrow_mut();
        pending.retain(|(source, _)| source.strong_count() > 0);
        for event in events.take_sessions() {
            if event.source.strong_count() > 0
                && let Ok(session) = event.session.resolve()
                && let Ok(control) = SessionControl::from_interface(session)
                && control.pid != 0
                && pending_session(&pending, &control, |s| s.ptr_eq(&event.source)).is_none()
            {
                pending.push((event.source, SessionRecord::new(control)));
            }
        }
        pending.retain(|(_, s)| !s.control.expired().unwrap_or(false));
        pending
    }

    pub(super) fn prune(&self, events: &AudioEvents) {
        drop(self.pending(events));
    }

    pub(super) fn visit(
        &self,
        events: &AudioEvents,
        enumerate: impl FnOnce(&mut SessionVisitor<'_>) -> super::Result<()>,
        dispatch: &mut SessionVisitor<'_>,
    ) -> super::Result<()> {
        let mut pending = self.pending(events);
        if pending.is_empty() {
            return enumerate(dispatch);
        }
        let result = enumerate(&mut |id, visit| {
            let SessionVisit::Session(control, None) = visit else {
                return dispatch(id, visit);
            };
            let duplicate =
                pending_session(&pending, &control, |s| s.upgrade().as_deref() == Some(id));
            let control = match duplicate {
                Some(index) => pending.swap_remove(index).1.control.with_alternate(control),
                None => control,
            };
            dispatch(id, SessionVisit::Session(control, None));
        });
        for (source, session) in pending.iter() {
            if let Some(id) = source.upgrade() {
                dispatch(&id, SessionVisit::Session(session.control.clone(), None));
            }
        }
        result
    }
}

// 구독과 장치 열거자를 모두 해제한 뒤 COM이 종료되도록 선언 순서 유지
fn connect() -> Option<(IMMDeviceEnumerator, ComApartment)> {
    let apartment = ComApartment::initialize(COINIT_MULTITHREADED).ok()?;
    Some((unsafe { device_enumerator() }.ok()?, apartment))
}

fn listen(
    wake: Weak<AudioWake>,
    updates: &SubscriptionUpdates,
    retry: Duration,
    mut connect: impl FnMut() -> Option<(IMMDeviceEnumerator, ComApartment)>,
) {
    let mut connection = None;
    let mut subscriptions: Vec<SessionSubscription> = Vec::new();
    let mut pending = Vec::new();
    while updates.receive(&mut pending, retry, |id| {
        subscriptions.iter().any(|sub| sub.client.source.ptr_eq(id))
    }) {
        subscriptions.retain(|sub| sub.client.source.strong_count() > 0);
        // COM 초기화에 실패해도 첫 구독 요청을 잃지 않도록 재시도
        if connection.is_none() && !pending.is_empty() {
            connection = connect();
        }
        let previously_subscribed = subscriptions.len();
        pending.retain(|source| {
            if source.strong_count() == 0 {
                return false;
            }
            let Some(sub) = connection
                .as_ref()
                .and_then(|(devices, _)| SessionSubscription::open(devices, &wake, source))
            else {
                return true;
            };
            subscriptions.push(sub);
            false
        });
        if subscriptions.len() != previously_subscribed
            && let Some(wake) = wake.upgrade()
        {
            wake.notify();
        }
    }
}

// 연결된 장치 전체를 한 번에 전달하므로 작업 스레드가 바쁠 때는 최신 목록 하나만 보관
#[derive(Default)]
struct SubscriptionUpdates {
    next: Mutex<Update>,
    ready: Condvar,
}

#[derive(Default)]
enum Update {
    #[default]
    Idle,
    Devices(EndpointSubscriptions),
    Stop,
}

impl SubscriptionUpdates {
    // UI와 구독 스레드 사이에서만 잠금. COM 콜백과 장치 조회는 잠금 밖에서 실행
    fn send(&self, update: Update) {
        *self.next.lock().unwrap() = update;
        self.ready.notify_one();
    }

    fn receive(
        &self,
        pending: &mut EndpointSubscriptions,
        retry: Duration,
        subscribed: impl Fn(&Weak<str>) -> bool,
    ) -> bool {
        let idle = |state: &mut Update| matches!(state, Update::Idle);
        let next = self.next.lock().unwrap();
        let mut next = if pending.is_empty() {
            self.ready.wait_while(next, idle).unwrap()
        } else {
            self.ready.wait_timeout_while(next, retry, idle).unwrap().0
        };
        if matches!(*next, Update::Stop) {
            return false;
        }
        if let Update::Devices(current) = std::mem::take(&mut *next) {
            drop(next);
            *pending = current;
            pending.retain(|id| !subscribed(id));
        }
        true
    }
}

impl Drop for SessionNotifications {
    fn drop(&mut self) {
        if let Some(updates) = self.updates.upgrade() {
            updates.send(Update::Stop);
        }
    }
}

struct SessionSubscription {
    manager: IAudioSessionManager2,
    client: ComObject<SessionCreated>,
}

impl SessionSubscription {
    fn open(
        devices: &IMMDeviceEnumerator,
        wake: &Weak<AudioWake>,
        source: &Weak<str>,
    ) -> Option<Self> {
        let wide = crate::wide::to_wide(&source.upgrade()?);
        let device = unsafe { devices.GetDevice(PCWSTR(wide.as_ptr())) }.ok()?;
        let manager = session_manager(&device).ok()?;
        let client = ComObject::new(SessionCreated {
            wake: wake.clone(),
            source: source.clone(),
        });
        unsafe { manager.RegisterSessionNotification(client.as_interface()) }.ok()?;
        let subscription = Self { manager, client };
        // GetCount를 한 번 호출해야 세션 생성 알림이 오기 시작함
        session_snapshot(&subscription.manager).ok()?;
        Some(subscription)
    }
}

impl Drop for SessionSubscription {
    fn drop(&mut self) {
        unsafe {
            let _ = self
                .manager
                .UnregisterSessionNotification(self.client.as_interface());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use windows::core::Interface;

    #[test]
    fn failed_worker_startup_retries_the_first_batch_and_honors_shutdown() {
        let updates = Arc::default();
        let events = SessionNotifications::new(&updates);
        let output = Arc::<str>::from("speakers");
        assert!(events.subscribe(vec![Arc::downgrade(&output)]));
        let mut attempts = 0;
        listen(Weak::new(), &updates, Duration::ZERO, || {
            attempts += 1;
            if attempts == 2 {
                updates.send(Update::Stop);
            }
            None
        });
        assert_eq!(attempts, 2);
    }

    #[test]
    fn subscription_updates_retry_pending_outputs_and_wake_on_removal_or_shutdown() {
        let updates = Arc::default();
        let events = SessionNotifications::new(&updates);
        let send = |current| assert!(events.subscribe(current));
        let mut pending = Vec::new();
        let receive =
            |pending: &mut _| updates.receive(pending, std::time::Duration::ZERO, |_| false);
        let source = Arc::<str>::from("b");
        let fresh = Arc::<str>::from("b");
        send(vec![Arc::downgrade(&source)]);
        assert!(receive(&mut pending));
        assert!(receive(&mut pending)); // 등록 실패 후 새 장치 없이 재시도
        assert_eq!(pending.len(), 1);
        let added = Arc::<str>::from("a");
        send(Vec::new());
        send(vec![Arc::downgrade(&source)]);
        send(vec![Arc::downgrade(&added), Arc::downgrade(&fresh)]);
        assert!(receive(&mut pending));
        assert!(pending[0].ptr_eq(&Arc::downgrade(&added)));
        assert!(pending[1].ptr_eq(&Arc::downgrade(&fresh)));
        assert_eq!(pending.len(), 2);
        send(pending.clone());
        assert!(
            updates.receive(&mut pending, std::time::Duration::ZERO, |id| id
                .ptr_eq(&Arc::downgrade(&added)))
        );
        assert_eq!(pending.len(), 1);
        assert!(pending[0].ptr_eq(&Arc::downgrade(&fresh)));
        send(Vec::new());
        assert!(receive(&mut pending) && pending.is_empty());
        drop(events);
        assert!(!receive(&mut pending));
        pending.push(Arc::downgrade(&source));
        assert!(!receive(&mut pending));
    }

    #[test]
    fn callback_only_session_survives_until_the_enumerator_reports_it_once() {
        let _ui = ComApartment::sta().unwrap();
        let incoming = AudioEvents::new(|| true);
        let wake = &incoming.wake;
        let events = SessionNotifications::new(&Arc::default());
        let lifetime = Arc::<str>::from("first");
        assert!(!events.subscribe(Vec::new()));
        let source = Arc::downgrade(&lifetime);
        let weak = Arc::downgrade(wake);
        thread::spawn(move || {
            let _mta = ComApartment::initialize(COINIT_MULTITHREADED).unwrap();
            let client: IAudioSessionNotification = SessionCreated { wake: weak, source }.into();
            let synthetic = super::super::test_session::session("new-session", false);
            synthetic.state.fail_read.set(true);
            let control: IAudioSessionControl = synthetic.control.interface.cast().unwrap();
            unsafe { client.OnSessionCreated(&control) }.unwrap();
        })
        .join()
        .unwrap();
        assert!(wake.take());
        // 장치 변경을 먼저 처리해도 방금 받은 세션은 다음 조회까지 남아야 함
        wake.device_changed(None);
        assert!(incoming.take_devices(|_| panic!("unexpected removal")));
        let enumerated = super::super::test_session::session("new-session", false);
        enumerated.state.fail_write.set(true);
        for (enumerate_on, paired) in [("second", false), ("first", true), ("first", false)] {
            let mut seen = Vec::new();
            events
                .visit(
                    &incoming,
                    |emit| {
                        emit(enumerate_on, enumerated.unresolved());
                        Ok(())
                    },
                    &mut |output, visit| match visit {
                        SessionVisit::Session(control, None) => {
                            assert_eq!(control.instance_id().as_deref(), Some("new-session"));
                            if paired {
                                let (volume, muted) =
                                    control.read_volume(std::convert::identity).unwrap();
                                assert!(!muted);
                                control
                                    .with_volume(&volume, |v| unsafe {
                                        v.SetMute(false, std::ptr::null())
                                    })
                                    .unwrap();
                            }
                            seen.push(output.to_owned());
                        }
                        _ => panic!("unexpected session visit"),
                    },
                )
                .unwrap();
            if enumerate_on == "second" {
                assert_eq!(seen, ["second", "first"]);
            } else {
                assert_eq!(seen, ["first"]);
            }
        }
        assert!(events.pending(&incoming).is_empty());
    }

    #[test]
    fn session_creation_bursts_post_once_until_consumed() {
        let posts = Arc::new(AtomicUsize::new(0));
        let wake = AudioEvents::new({
            let posts = posts.clone();
            move || {
                posts.fetch_add(1, Ordering::Relaxed);
                true
            }
        })
        .wake;
        let lifetime = Arc::<str>::from("test output");
        let client: IAudioSessionNotification = SessionCreated {
            wake: Arc::downgrade(&wake),
            source: Arc::downgrade(&lifetime),
        }
        .into();
        let created = || unsafe {
            client
                .OnSessionCreated(None::<&IAudioSessionControl>)
                .unwrap()
        };
        for _ in 0..128 {
            created();
        }
        assert_eq!(posts.load(Ordering::Relaxed), 1);
        assert!(wake.take());
        assert!(!wake.take());
        created();
        assert_eq!(posts.load(Ordering::Relaxed), 2);
        assert!(wake.take());
        wake.disconnect();
        created();
        drop(wake);
        created();
        assert_eq!(posts.load(Ordering::Relaxed), 2);
    }
}
