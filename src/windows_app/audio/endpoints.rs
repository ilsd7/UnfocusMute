use super::session::co_task_mem_string;
use super::wake::AudioWake;
use super::{AppError, Context, Result, keep_available};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, DEVICE_STATE_ACTIVE, EDataFlow, ERole, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, IMMNotificationClient, IMMNotificationClient_Impl, MMDeviceEnumerator,
    eMultimedia, eRender,
};
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
use windows::core::{ComObject, PCWSTR, implement};

pub(super) struct EndpointNotification {
    enumerator: IMMDeviceEnumerator,
    client: ComObject<EndpointNotificationClient>,
    removed: Receiver<String>,
}

impl EndpointNotification {
    pub(super) unsafe fn new(
        enumerator: &IMMDeviceEnumerator,
        wake: &Arc<AudioWake>,
    ) -> Result<Self> {
        let (removed_tx, removed) = mpsc::channel();
        let client = ComObject::new(EndpointNotificationClient {
            changed: AtomicBool::new(false),
            wake: Arc::downgrade(wake),
            removed: removed_tx,
        });
        unsafe { enumerator.RegisterEndpointNotificationCallback(client.as_interface()) }
            .context("register audio endpoint notification")?;

        Ok(Self {
            enumerator: enumerator.clone(),
            client,
            removed,
        })
    }

    pub(super) fn take_changes(&self, mut disconnected: impl FnMut(&str)) -> bool {
        // 장치 ID를 큐에 넣은 뒤 changed를 게시하므로 보통은 채널을 확인할 필요가 없음
        if !self.client.changed.load(Ordering::Acquire)
            || !self.client.changed.swap(false, Ordering::AcqRel)
        {
            return false;
        }
        for id in self.removed.try_iter() {
            disconnected(&id);
        }
        true
    }
}

impl Drop for EndpointNotification {
    fn drop(&mut self) {
        unsafe {
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(self.client.as_interface());
        }
    }
}

#[implement(IMMNotificationClient)]
struct EndpointNotificationClient {
    changed: AtomicBool,
    wake: std::sync::Weak<AudioWake>,
    removed: Sender<String>,
}

impl EndpointNotificationClient {
    fn topology_changed(&self, removed: Option<&PCWSTR>) {
        if let Some(device) = removed
            && !device.is_null()
            && let Ok(id) = unsafe { device.to_string() }
        {
            let _ = self.removed.send(id);
        }
        self.changed.store(true, Ordering::Release);
        if let Some(wake) = self.wake.upgrade() {
            wake.notify();
        }
    }
}

#[allow(non_snake_case)]
impl IMMNotificationClient_Impl for EndpointNotificationClient_Impl {
    fn OnDeviceStateChanged(
        &self,
        device: &PCWSTR,
        state: DEVICE_STATE,
    ) -> windows::core::Result<()> {
        self.topology_changed((state != DEVICE_STATE_ACTIVE).then_some(device));
        Ok(())
    }

    fn OnDeviceAdded(&self, _pwstrdeviceid: &PCWSTR) -> windows::core::Result<()> {
        self.topology_changed(None);
        Ok(())
    }

    fn OnDeviceRemoved(&self, device: &PCWSTR) -> windows::core::Result<()> {
        self.topology_changed(Some(device));
        Ok(())
    }

    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _pwstrdefaultdeviceid: &PCWSTR,
    ) -> windows::core::Result<()> {
        if flow == eRender && role == eMultimedia {
            self.topology_changed(None);
        }
        Ok(())
    }

    fn OnPropertyValueChanged(
        &self,
        _pwstrdeviceid: &PCWSTR,
        _key: &PROPERTYKEY,
    ) -> windows::core::Result<()> {
        // 장치 속성만 바뀌면 기존 세션 관리자를 계속 사용
        Ok(())
    }
}

pub(super) unsafe fn device_enumerator() -> Result<IMMDeviceEnumerator> {
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
        .context("CoCreateInstance(MMDeviceEnumerator)")
}

// 출력 장치는 대개 몇 개뿐이라 ID순 벡터로 관리. 장치를 훑는 순서도 일정하게 유지됨
pub(super) type Endpoints<T> = Vec<(String, T)>;

pub(super) fn endpoint_index<K: AsRef<str>, T>(
    entries: &[(K, T)],
    id: &str,
) -> std::result::Result<usize, usize> {
    entries.binary_search_by(|(key, _)| key.as_ref().cmp(id))
}

pub(super) fn session_manager(device: &IMMDevice) -> Result<IAudioSessionManager2> {
    unsafe { device.Activate(CLSCTX_ALL, None) }
        .context("IMMDevice::Activate(IAudioSessionManager2)")
}

pub(super) fn active_render_devices(
    enumerator: &IMMDeviceEnumerator,
) -> Result<(Endpoints<IMMDevice>, Option<AppError>)> {
    unsafe {
        let collection = enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .context("IMMDeviceEnumerator::EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)")?;
        let count = collection
            .GetCount()
            .context("IMMDeviceCollection::GetCount")?;
        let mut devices = Endpoints::new();
        let mut failure = None;
        for i in 0..count {
            let device = collection.Item(i).context("IMMDeviceCollection::Item");
            let Some(device) = keep_available(device, &mut failure) else {
                continue;
            };
            let id = device.GetId().context("IMMDevice::GetId").and_then(|id| {
                co_task_mem_string(id).context("IMMDevice::GetId returned an empty ID")
            });
            if let Some(id) = keep_available(id, &mut failure) {
                match endpoint_index(&devices, &id) {
                    Ok(i) => {
                        devices[i].1 = device;
                        failure.get_or_insert_with(|| {
                            AppError::from("duplicate ID in active audio outputs")
                        });
                    }
                    Err(i) => devices.insert(i, (id, device)),
                }
            }
        }
        Ok((devices, failure))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Media::Audio::eCapture;
    use windows::core::w;

    #[test]
    fn metadata_does_not_invalidate_render_sessions() {
        let wake = Arc::new(AudioWake::new(|| true));
        let (removed, removed_ids) = mpsc::channel();
        let callback = ComObject::new(EndpointNotificationClient {
            changed: AtomicBool::new(false),
            wake: Arc::downgrade(&wake),
            removed,
        });
        let changed = &callback.changed;
        let client = callback.as_interface::<IMMNotificationClient>();
        let device = w!("test-device");
        unsafe {
            client
                .OnDefaultDeviceChanged(eCapture, eMultimedia, device)
                .unwrap();
            assert!(!changed.load(Ordering::Acquire) && !wake.take());
            client
                .OnPropertyValueChanged(device, PROPERTYKEY::default())
                .unwrap();
            assert!(!changed.swap(false, Ordering::AcqRel) && !wake.take());
            client
                .OnDefaultDeviceChanged(eRender, eMultimedia, device)
                .unwrap();
            assert!(changed.swap(false, Ordering::AcqRel) && wake.take());
            assert!(removed_ids.try_recv().is_err());
            client.OnDeviceRemoved(device).unwrap();
            client.OnDeviceAdded(device).unwrap();
            assert_eq!(removed_ids.try_recv().unwrap(), "test-device");
            assert!(changed.load(Ordering::Acquire) && wake.take());
        }
    }
}
