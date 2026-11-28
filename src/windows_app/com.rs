use std::{marker::PhantomData, rc::Rc};
use windows::Win32::System::Com::{
    COINIT, COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize,
};

// COM 초기화는 호출한 스레드에서 해제해야 함
pub(super) struct ComApartment(PhantomData<Rc<()>>);

impl ComApartment {
    pub(super) fn initialize(model: COINIT) -> windows::core::Result<Self> {
        unsafe { CoInitializeEx(None, model) }.ok()?;
        Ok(Self(PhantomData))
    }

    pub(super) fn sta() -> windows::core::Result<Self> {
        Self::initialize(COINIT_APARTMENTTHREADED)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}
