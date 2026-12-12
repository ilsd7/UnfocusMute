use crate::windows_app::error::{AppError, Context, Result};
use std::sync::Arc;
use windows::Win32::Media::Audio::{IAudioSessionManager2, IMMDeviceEnumerator};

mod endpoints;
mod live;
mod mute;
mod notifications;
mod outputs;
mod playback;
mod process_picker;
mod recovery;
mod session;
#[cfg(test)]
mod test_session;
mod wake;
use endpoints::{EndpointNotification, active_render_devices, device_enumerator, session_manager};
use notifications::SessionNotifications;
use outputs::RenderOutputs;
use session::{SessionControl, SessionSource, SessionVisit, SessionVisitor, session_snapshot};
use wake::AudioWake;

pub struct AudioController {
    wake: Arc<AudioWake>,
    session_notifications: Option<SessionNotifications>,
    enumerator: IMMDeviceEnumerator,
    outputs: RenderOutputs<IAudioSessionManager2>,
    endpoint_notification: Option<EndpointNotification>,
}

pub(crate) use live::LiveMutes;
pub(super) use mute::apply_mute_plan;
pub(crate) use recovery::MuteRecovery;

impl Drop for AudioController {
    fn drop(&mut self) {
        self.wake.disconnect();
    }
}

impl AudioController {
    pub fn new(post_change: impl Fn() -> bool + Send + Sync + 'static) -> Result<Self> {
        let mut controller = Self {
            enumerator: unsafe { device_enumerator()? },
            wake: Arc::new(AudioWake::new(post_change)),
            session_notifications: None,
            outputs: RenderOutputs::new(),
            endpoint_notification: None,
        };
        controller.refresh_endpoints()?;
        Ok(controller)
    }

    pub fn take_notification(&self) -> bool {
        self.wake.take()
    }

    pub fn prune_announcements(&self) {
        if let Some(events) = &self.session_notifications {
            events.prune();
        }
    }

    pub fn refresh_endpoints(&mut self) -> Result<()> {
        let notified = match &self.endpoint_notification {
            Some(events) => {
                let changed = events.take_changed();
                for id in events.removed.try_iter() {
                    self.outputs.disconnected(&id);
                }
                changed
            }
            None => {
                self.endpoint_notification =
                    unsafe { EndpointNotification::new(&self.enumerator, &self.wake) }.ok();
                true
            }
        };
        if !notified
            && !self
                .outputs
                .needs_refresh(self.session_notifications.is_some())
        {
            return Ok(());
        }
        let devices = active_render_devices(&self.enumerator);
        let start = self.session_notifications.is_none();
        if let Some(current) = self.outputs.refresh(devices, session_manager, start) {
            if start {
                self.session_notifications = SessionNotifications::start(&self.wake);
            }
            if let Some(events) = &self.session_notifications
                && events.endpoints.send(current).is_err()
            {
                self.session_notifications = None;
            }
        }
        if let Some(error) = &self.outputs.error
            && self.outputs.connected().next().is_none()
        {
            return Err(error.clone());
        }
        Ok(())
    }

    fn enumerate_controls(&self, dispatch: &mut SessionVisitor<'_>) -> Result<()> {
        for (id, manager) in self.outputs.connected() {
            if let Err(error) = enumerate_manager_controls(id, manager, dispatch) {
                self.outputs.invalidate(id);
                dispatch(id, SessionVisit::Unreadable(error));
            } else if self.outputs.incomplete {
                // 일부 장치를 식별하지 못해도 이미 조회한 출력은 새 장치와 구분
                dispatch(id, SessionVisit::ScannedOutput);
            }
        }
        if let Some(error) = &self.outputs.error {
            for id in self.outputs.unavailable() {
                dispatch(id, SessionVisit::Unreadable(error.clone()));
            }
            if self.outputs.incomplete {
                return Err(error.clone());
            }
        }
        Ok(())
    }
}

impl SessionSource for &AudioController {
    fn output_generation(&self, id: &str) -> u64 {
        self.outputs.generation(id)
    }

    fn lost_output(&self, id: &str, observed_generation: u64) -> bool {
        self.outputs.lost(id, observed_generation)
    }

    fn visit_controls(
        &self,
        with_announcements: bool,
        visit: &mut SessionVisitor<'_>,
    ) -> Result<()> {
        if with_announcements && let Some(notifications) = &self.session_notifications {
            notifications.visit(|emit| self.enumerate_controls(emit), visit)
        } else {
            self.enumerate_controls(visit)
        }
    }
}

fn keep_available<T, E>(result: std::result::Result<T, E>, failure: &mut Option<E>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            failure.get_or_insert(error);
            None
        }
    }
}

fn enumerate_manager_controls(
    id: &str,
    manager: &IAudioSessionManager2,
    dispatch: &mut SessionVisitor<'_>,
) -> Result<()> {
    let (sessions, count) = session_snapshot(manager)?;
    if count < 0 {
        return Err(AppError::from("audio session count unavailable"));
    }
    for index in 0..count {
        let session = unsafe { sessions.GetSession(index) }
            .context("IAudioSessionEnumerator::GetSession")
            .and_then(SessionControl::from_interface);
        let visit = session.map_or_else(SessionVisit::Unreadable, |control| {
            SessionVisit::Session(control, None)
        });
        dispatch(id, visit);
    }
    Ok(())
}
