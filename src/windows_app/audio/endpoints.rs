use super::session::co_task_mem_string;
use super::wake::AudioWake;
use super::{AppError, Context, Result, keep_available};
use std::sync::{Arc, Weak};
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
}

impl EndpointNotification {
    pub(super) unsafe fn new(
        enumerator: &IMMDeviceEnumerator,
        wake: &Arc<AudioWake>,
    ) -> Result<Self> {
        let client = ComObject::new(EndpointNotificationClient(Arc::downgrade(wake)));
        unsafe { enumerator.RegisterEndpointNotificationCallback(client.as_interface()) }
            .context("register audio endpoint notification")?;

        Ok(Self {
            enumerator: enumerator.clone(),
            client,
        })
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
struct EndpointNotificationClient(Weak<AudioWake>);

impl EndpointNotificationClient {
    fn topology_changed(&self, removed: Option<&PCWSTR>) {
        if let Some(wake) = self.0.upgrade() {
            let id = removed
                .filter(|id| !id.is_null())
                .and_then(|id| unsafe { id.to_string().ok() });
            wake.device_changed(id);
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
    use super::super::wake::AudioEvents;
    use super::*;
    use windows::Win32::Media::Audio::eCapture;
    use windows::core::w;

    #[test]
    fn metadata_does_not_invalidate_render_sessions() {
        let events = AudioEvents::new(|| true);
        let wake = &events.wake;
        let callback = ComObject::new(EndpointNotificationClient(Arc::downgrade(wake)));
        let changed = || events.take_devices(|_| panic!("unexpected removal"));
        let client = callback.as_interface::<IMMNotificationClient>();
        let device = w!("test-device");
        unsafe {
            client
                .OnDefaultDeviceChanged(eCapture, eMultimedia, device)
                .unwrap();
            assert!(!changed() && !wake.take());
            client
                .OnPropertyValueChanged(device, PROPERTYKEY::default())
                .unwrap();
            assert!(!changed() && !wake.take());
            client
                .OnDefaultDeviceChanged(eRender, eMultimedia, device)
                .unwrap();
            assert!(changed() && wake.take());
            assert!(!changed());
            client.OnDeviceRemoved(device).unwrap();
            client.OnDeviceAdded(device).unwrap();
            client.OnDeviceRemoved(w!("second-device")).unwrap();
            assert!(events.take_sessions().is_empty());
            let mut ids = Vec::new();
            assert!(events.take_devices(|id| ids.push(id.to_owned())) && wake.take());
            assert_eq!(ids, ["test-device", "second-device"]);
            assert!(!changed());
        }
    }
}
