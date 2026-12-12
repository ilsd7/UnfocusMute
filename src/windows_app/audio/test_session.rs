use super::session::{SessionControl, SessionSource, SessionVisit, SessionVisitor};
use crate::windows_app::process::ProcessNameResolver;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use windows::Win32::Media::Audio::{
    AudioSessionState, AudioSessionStateActive, AudioSessionStateExpired,
    AudioSessionStateInactive, IAudioSessionControl_Impl, IAudioSessionControl2,
    IAudioSessionControl2_Impl, IAudioSessionEvents, ISimpleAudioVolume, ISimpleAudioVolume_Impl,
};
use windows::Win32::System::Com::CoTaskMemAlloc;
use windows::core::{BOOL, GUID, HRESULT, PCWSTR, PWSTR, Ref, Result, implement};

#[derive(Default)]
pub(super) struct Flag(AtomicBool);

impl Flag {
    pub(super) fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    pub(super) fn set(&self, value: bool) {
        self.0.store(value, Ordering::Relaxed);
    }
}

#[derive(Clone)]
pub(super) struct NamedSession {
    pub(super) control: SessionControl,
    pub(super) process_name: &'static str,
    pub(super) state: Arc<SessionState>,
}

impl NamedSession {
    pub(super) fn with_process(mut self, name: &'static str, pid: u32) -> Self {
        self.process_name = name;
        self.control.pid = pid;
        self
    }

    pub(super) fn visit(&self) -> SessionVisit<'static> {
        SessionVisit::Session(self.control.clone(), Some(self.process_name))
    }

    pub(super) fn unresolved(&self) -> SessionVisit<'static> {
        SessionVisit::Session(self.control.clone(), None)
    }
}

#[derive(Default)]
pub(super) struct Outputs<'a> {
    rows: Vec<(&'a str, SessionVisit<'static>)>,
    active: Option<&'a [&'a str]>,
    reconnected: Option<&'a str>,
    error: Option<&'static str>,
    before_read: Option<&'a dyn Fn()>,
}

impl<'a> Outputs<'a> {
    pub(super) fn new(
        rows: impl IntoIterator<Item = (&'a str, SessionVisit<'static>)>,
        error: Option<&'static str>,
    ) -> Self {
        Self {
            rows: rows.into_iter().collect(),
            error,
            ..Self::default()
        }
    }

    pub(super) fn named(rows: &[(&'a str, &NamedSession)]) -> Self {
        Self::new(
            rows.iter().map(|&(id, session)| (id, session.visit())),
            None,
        )
    }

    pub(super) fn at(id: &'a str, sessions: &[&NamedSession]) -> Self {
        Self::new(sessions.iter().map(|s| (id, s.visit())), None)
    }

    pub(super) fn with_devices(mut self, active: &'a [&'a str]) -> Self {
        self.active = Some(active);
        self
    }

    pub(super) fn after_reconnect(mut self, id: &'a str) -> Self {
        self.reconnected = Some(id);
        self
    }

    pub(super) fn before_read(mut self, inspect: &'a dyn Fn()) -> Self {
        self.before_read = Some(inspect);
        self
    }
}

impl SessionSource for Outputs<'_> {
    fn output_generation(&self, id: &str) -> u64 {
        u64::from(self.reconnected == Some(id))
    }

    fn lost_output(&self, id: &str, observed_generation: u64) -> bool {
        self.output_generation(id) > observed_generation
            || self.active.is_some_and(|active| !active.contains(&id))
    }

    fn visit_controls(
        &self,
        _with_announcements: bool,
        visit: &mut SessionVisitor<'_>,
    ) -> super::Result<()> {
        if let Some(inspect) = self.before_read {
            inspect();
        }
        for (output, event) in &self.rows {
            visit(output, event.clone());
        }
        self.error.map_or(Ok(()), |message| Err(message.into()))
    }

    fn session_name<'a>(
        names: &'a mut ProcessNameResolver,
        control: &SessionControl,
        reported: Option<&str>,
    ) -> Option<&'a str> {
        let name = names.name_with(
            control.pid,
            |_| reported.map(str::to_owned),
            || !control.expired().unwrap_or(false),
            || None,
        );
        assert_eq!(name, reported, "inconsistent name for PID {}", control.pid);
        name
    }

    fn process_name(names: &mut ProcessNameResolver, pid: u32) -> Option<&str> {
        names.name_with(pid, |_| None, || true, || None)
    }
}

#[derive(Default)]
pub(super) struct SessionState {
    pub(super) id_reads: AtomicUsize,
    pub(super) state_reads: AtomicUsize,
    pub(super) mute_writes: AtomicUsize,
    pub(super) muted: Arc<Flag>,
    pub(super) expired: Flag,
    pub(super) inactive: Flag,
    pub(super) hidden_id: Flag,
    pub(super) fail_read: Flag,
    pub(super) fail_next_read: Flag,
    pub(super) fail_write: Flag,
    pub(super) disconnected: Flag,
    state_error: Option<HRESULT>,
}

#[implement(IAudioSessionControl2, ISimpleAudioVolume)]
struct TestSession {
    instance: &'static str,
    state: Arc<SessionState>,
}

impl NamedSession {
    fn new(instance: &'static str, state: SessionState) -> Self {
        let state = Arc::new(state);
        let session = TestSession {
            instance,
            state: state.clone(),
        };
        Self {
            control: SessionControl::new(session.into(), std::process::id()),
            process_name: "game.exe",
            state,
        }
    }

    pub(super) fn muted(&self) -> bool {
        self.state.muted.get()
    }

    pub(super) fn set_muted(&self, muted: bool) {
        self.state.muted.set(muted);
    }

    pub(super) fn expire(&self) {
        self.state.expired.set(true);
    }

    pub(super) fn fresh_handle(&self, instance: &'static str) -> Self {
        Self::new(
            instance,
            SessionState {
                muted: self.state.muted.clone(),
                ..Default::default()
            },
        )
        .with_process(self.process_name, self.control.pid)
    }
}

pub(super) fn session(instance: &'static str, muted: bool) -> NamedSession {
    NamedSession::new(
        instance,
        SessionState {
            muted: Arc::new(Flag(muted.into())),
            ..Default::default()
        },
    )
}

pub(super) fn disconnectable_session(instance: &'static str, error: HRESULT) -> NamedSession {
    NamedSession::new(
        instance,
        SessionState {
            state_error: Some(error),
            ..Default::default()
        },
    )
}

#[allow(non_snake_case)]
impl IAudioSessionControl_Impl for TestSession_Impl {
    fn GetState(&self) -> Result<AudioSessionState> {
        self.state.state_reads.fetch_add(1, Ordering::Relaxed);
        if self.state.disconnected.get() {
            return Err(windows::core::Error::from_hresult(
                self.state.state_error.unwrap_or(HRESULT(-1)),
            ));
        }
        Ok(if self.state.expired.get() {
            AudioSessionStateExpired
        } else if self.state.inactive.get() {
            AudioSessionStateInactive
        } else {
            AudioSessionStateActive
        })
    }
    fn GetDisplayName(&self) -> Result<PWSTR> {
        Ok(PWSTR::null())
    }
    fn SetDisplayName(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn GetIconPath(&self) -> Result<PWSTR> {
        Ok(PWSTR::null())
    }
    fn SetIconPath(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn GetGroupingParam(&self) -> Result<GUID> {
        Ok(GUID::zeroed())
    }
    fn SetGroupingParam(&self, _: *const GUID, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn RegisterAudioSessionNotification(&self, _: Ref<IAudioSessionEvents>) -> Result<()> {
        Ok(())
    }
    fn UnregisterAudioSessionNotification(&self, _: Ref<IAudioSessionEvents>) -> Result<()> {
        Ok(())
    }
}

#[allow(non_snake_case)]
impl IAudioSessionControl2_Impl for TestSession_Impl {
    fn GetSessionIdentifier(&self) -> Result<PWSTR> {
        self.GetSessionInstanceIdentifier()
    }
    fn GetSessionInstanceIdentifier(&self) -> Result<PWSTR> {
        self.state.id_reads.fetch_add(1, Ordering::Relaxed);
        if self.state.hidden_id.get() {
            return Err(windows::core::Error::from_hresult(HRESULT(-1)));
        }
        let units = crate::wide::to_wide(self.instance);
        let ptr = unsafe { CoTaskMemAlloc(size_of_val(units.as_slice())) }.cast::<u16>();
        assert!(!ptr.is_null());
        unsafe { ptr.copy_from_nonoverlapping(units.as_ptr(), units.len()) };
        Ok(PWSTR(ptr))
    }
    fn GetProcessId(&self) -> Result<u32> {
        Ok(std::process::id())
    }
    fn IsSystemSoundsSession(&self) -> HRESULT {
        HRESULT(1)
    }
    fn SetDuckingPreference(&self, _: BOOL) -> Result<()> {
        Ok(())
    }
}

#[allow(non_snake_case)]
impl ISimpleAudioVolume_Impl for TestSession_Impl {
    fn SetMasterVolume(&self, _: f32, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn GetMasterVolume(&self) -> Result<f32> {
        Ok(1.0)
    }
    fn SetMute(&self, mute: BOOL, _: *const GUID) -> Result<()> {
        self.state.mute_writes.fetch_add(1, Ordering::Relaxed);
        if self.state.fail_write.get() || self.state.disconnected.get() {
            return Err(windows::core::Error::from_hresult(HRESULT(-1)));
        }
        self.state.muted.set(mute.as_bool());
        Ok(())
    }
    fn GetMute(&self) -> Result<BOOL> {
        if self.state.fail_next_read.0.swap(false, Ordering::Relaxed)
            || self.state.fail_read.get()
            || self.state.disconnected.get()
        {
            Err(windows::core::Error::from_hresult(HRESULT(-1)))
        } else {
            Ok(self.state.muted.get().into())
        }
    }
}
