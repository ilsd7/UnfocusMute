use super::Context;
use crate::windows_app::process::ProcessNameResolver;
use std::cell::{Cell, OnceCell};
use windows::Win32::Media::Audio::{
    AUDCLNT_E_DEVICE_INVALIDATED, AudioSessionState, AudioSessionStateExpired,
    IAudioSessionControl, IAudioSessionControl2, IAudioSessionEnumerator, IAudioSessionManager2,
    ISimpleAudioVolume,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::core::{BOOL, IUnknown, Interface, PWSTR};

#[derive(Clone)]
pub(in crate::windows_app) struct SessionControl {
    pub(super) interface: IAudioSessionControl2,
    pub(super) alternate: Option<IAudioSessionControl2>,
    pub(super) pid: u32,
    pub(super) output_generation: u64,
    identity: Cell<usize>,
}

#[derive(Clone)]
pub(super) struct SessionRecord {
    pub(super) control: SessionControl,
    pub(super) instance: Option<String>,
    pub(super) token: usize,
}

impl SessionRecord {
    pub(super) fn new(control: SessionControl) -> Self {
        Self::capture(control, None, None)
    }

    pub(super) fn capture(
        control: SessionControl,
        token: Option<usize>,
        instance: Option<String>,
    ) -> Self {
        Self {
            token: token.unwrap_or_else(|| control.identity_token()),
            instance: instance.or_else(|| control.instance_id()),
            control,
        }
    }

    pub(super) fn matching(current: &SessionControl) -> impl Fn(&SessionRecord) -> bool + '_ {
        let instance = OnceCell::new();
        move |held| {
            if held.control.pid != current.pid {
                return false;
            }
            if held.token == current.identity_token() {
                return true;
            }
            let Some(id) = instance.get_or_init(|| current.instance_id()) else {
                return false;
            };
            match &held.instance {
                Some(original) => original == id,
                None => held.control.instance_id().as_ref() == Some(id),
            }
        }
    }

    pub(super) fn instance_key(&self) -> (u32, Option<&str>) {
        (self.control.pid, self.instance.as_deref())
    }
}

#[cfg_attr(test, derive(Clone))]
pub(in crate::windows_app) enum SessionVisit<'a> {
    Session(SessionControl, Option<&'a str>),
    Unreadable(super::AppError),
    ScannedOutput,
}

pub(super) type SessionVisitor<'a> = dyn FnMut(&str, SessionVisit<'_>) + 'a;
pub(super) type VolumeReading = Result<(ISimpleAudioVolume, bool), String>;

pub(in crate::windows_app) trait SessionSource {
    fn output_generation(&self, id: &str) -> u64;

    fn lost_output(&self, id: &str, observed_generation: u64) -> bool;

    fn visit_controls(
        &self,
        with_announcements: bool,
        visit: &mut SessionVisitor<'_>,
    ) -> super::Result<()>;

    fn session_name<'a>(
        names: &'a mut ProcessNameResolver,
        control: &SessionControl,
        _reported: Option<&str>,
    ) -> Option<&'a str> {
        names.name_with_snapshot_if(control.pid, || !control.expired().unwrap_or(false))
    }

    fn visit_sessions(
        &self,
        mut names: Option<&mut ProcessNameResolver>,
        include_pid: Option<&dyn Fn(u32) -> bool>,
        visit: &mut SessionVisitor<'_>,
    ) -> super::Result<()> {
        self.visit_controls(names.is_some(), &mut |output, event| {
            let SessionVisit::Session(mut control, reported) = event else {
                return visit(output, event);
            };
            if control.pid == 0 || include_pid.is_some_and(|include| !include(control.pid)) {
                return;
            }
            control.output_generation = self.output_generation(output);
            let name = names
                .as_deref_mut()
                .and_then(|names| Self::session_name(names, &control, reported));
            visit(output, SessionVisit::Session(control, name));
        })
    }

    fn process_name(names: &mut ProcessNameResolver, pid: u32) -> Option<&str> {
        names.name(pid)
    }
}

pub(super) fn session_snapshot(
    manager: &IAudioSessionManager2,
) -> super::Result<(IAudioSessionEnumerator, i32)> {
    let sessions = unsafe { manager.GetSessionEnumerator() }
        .context("IAudioSessionManager2::GetSessionEnumerator")?;
    let count = unsafe { sessions.GetCount() }.context("IAudioSessionEnumerator::GetCount")?;
    Ok((sessions, count))
}

pub(super) fn unavailable_process_name(pid: u32) -> String {
    format!("audio process name unavailable for PID {pid}")
}

impl SessionControl {
    pub(super) fn new(interface: IAudioSessionControl2, pid: u32) -> Self {
        Self {
            interface,
            alternate: None,
            pid,
            output_generation: 0,
            identity: Cell::new(0),
        }
    }

    pub(super) fn from_interface(session: IAudioSessionControl) -> super::Result<Self> {
        let interface: IAudioSessionControl2 = session
            .cast()
            .context("QueryInterface(IAudioSessionControl2)")?;
        let pid =
            unsafe { interface.GetProcessId() }.context("IAudioSessionControl2::GetProcessId")?;
        Ok(Self::new(interface, pid))
    }

    pub(super) fn with_alternate(mut self, other: Self) -> Self {
        if self.interface.as_raw() != other.interface.as_raw() {
            self.alternate = Some(other.interface);
        }
        self
    }

    pub(super) fn untried_handle(&self, tried: &Self) -> Option<Self> {
        let interface = std::iter::once(&self.interface)
            .chain(&self.alternate)
            .find(|i| {
                i.as_raw() != tried.interface.as_raw()
                    && tried
                        .alternate
                        .as_ref()
                        .is_none_or(|old| i.as_raw() != old.as_raw())
            })?;
        let mut next = Self::new(interface.clone(), self.pid);
        next.output_generation = self.output_generation;
        Some(next)
    }

    pub(super) fn state(&self) -> windows::core::Result<AudioSessionState> {
        let read = |interface: &IAudioSessionControl2| match unsafe { interface.GetState() } {
            Err(error) if error.code() == AUDCLNT_E_DEVICE_INVALIDATED => {
                Ok(AudioSessionStateExpired)
            }
            state => state,
        };
        let first = read(&self.interface);
        if let Some(other) = &self.alternate
            && !first
                .as_ref()
                .is_ok_and(|&state| state != AudioSessionStateExpired)
        {
            let next = read(other);
            return if next == Ok(AudioSessionStateExpired) {
                first
            } else {
                next
            };
        }
        first
    }

    pub(super) fn expired(&self) -> windows::core::Result<bool> {
        self.state().map(|state| state == AudioSessionStateExpired)
    }

    fn volume(&self) -> windows::core::Result<ISimpleAudioVolume> {
        self.interface
            .cast()
            .or_else(|error| self.alternate.as_ref().ok_or(error)?.cast())
    }

    pub(super) fn with_volume<T>(
        &self,
        volume: &ISimpleAudioVolume,
        apply: impl Fn(&ISimpleAudioVolume) -> windows::core::Result<T>,
    ) -> windows::core::Result<T> {
        apply(volume).or_else(|error| {
            let other = self
                .alternate
                .as_ref()
                .and_then(|i| i.cast::<ISimpleAudioVolume>().ok())
                .filter(|v| v.as_raw() != volume.as_raw())
                .ok_or(error)?;
            apply(&other)
        })
    }

    pub(super) fn read_volume<T>(
        &self,
        name: &str,
        resolve_mute: impl FnOnce(windows::core::Result<bool>) -> windows::core::Result<T>,
    ) -> Result<(ISimpleAudioVolume, T), String> {
        let detail = |op, err| format!("{op} for {name} (PID {}): {err}", self.pid);
        let volume = self
            .volume()
            .map_err(|e| detail("QueryInterface(ISimpleAudioVolume)", e))?;
        let muted = resolve_mute(self.with_volume(&volume, session_muted))
            .map_err(|e| detail("ISimpleAudioVolume::GetMute", e))?;
        Ok((volume, muted))
    }

    pub(super) fn muted(&self) -> windows::core::Result<bool> {
        self.with_volume(&self.volume()?, session_muted)
    }

    pub(super) fn may_need_restore(&self) -> bool {
        !self.expired().unwrap_or(false) && self.muted().unwrap_or(true)
    }

    pub(super) fn live_for_recovery(&self) -> Option<bool> {
        self.expired()
            .map(|expired| !expired)
            .ok()
            .or_else(|| self.muted().ok().map(|_| true))
    }

    pub(super) fn instance_id(&self) -> Option<String> {
        let read = |control: &IAudioSessionControl2| unsafe {
            co_task_mem_string(control.GetSessionInstanceIdentifier().ok()?)
        };
        read(&self.interface).or_else(|| read(self.alternate.as_ref()?))
    }

    pub(super) fn identity_token(&self) -> usize {
        let token = self.identity.get();
        if token != 0 {
            return token;
        }
        // 조회 실패 시 쓴 인터페이스 주소는 캐시에 남기지 않고 다음에 다시 확인
        let Ok(identity) = self.interface.cast::<IUnknown>() else {
            return self.interface.as_raw() as usize;
        };
        let token = identity.as_raw() as usize;
        self.identity.set(token);
        token
    }
}

pub(super) fn session_muted(volume: &ISimpleAudioVolume) -> windows::core::Result<bool> {
    unsafe { volume.GetMute() }.map(BOOL::as_bool)
}

struct TaskString(PWSTR);
impl Drop for TaskString {
    fn drop(&mut self) {
        unsafe {
            CoTaskMemFree(Some(self.0.as_ptr().cast()));
        }
    }
}

pub(super) unsafe fn co_task_mem_string(value: PWSTR) -> Option<String> {
    if value.is_null() {
        return None;
    }
    let owned = TaskString(value);
    let text = unsafe { owned.0.as_wide() };
    (!text.is_empty()).then(|| String::from_utf16_lossy(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::CoTaskMemAlloc;

    #[test]
    fn task_strings_handle_empty_unicode_and_malformed_identifiers() {
        assert_eq!(unsafe { co_task_mem_string(PWSTR::null()) }, None);
        for (units, expected) in [
            (&[0][..], None),
            (&[97, 98, 99, 45, 49, 0], Some("abc-1")),
            (&[0xd55c, 0xae00, 0], Some("\u{d55c}\u{ae00}")),
            (&[0xd800, 0], Some("\u{fffd}")),
        ] {
            let ptr = unsafe { CoTaskMemAlloc(size_of_val(units)) }.cast::<u16>();
            assert!(!ptr.is_null());
            unsafe { ptr.copy_from_nonoverlapping(units.as_ptr(), units.len()) };
            assert_eq!(
                unsafe { co_task_mem_string(PWSTR(ptr)) }.as_deref(),
                expected
            );
        }
    }
}
