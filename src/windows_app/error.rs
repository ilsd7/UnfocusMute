use std::borrow::Cow;

pub type Result<T> = std::result::Result<T, AppError>;

pub type AppError = Cow<'static, str>;

// 공개 이슈에 붙여 넣을 수 있어 COM에서 받은 설명 대신 호출 이름과 오류 코드만 남김
#[cold]
pub(super) fn windows_error(
    operation: impl std::fmt::Display,
    error: windows::core::Error,
) -> String {
    format!("{operation}: HRESULT 0x{:08X}", error.code().0)
}

#[cold]
pub(super) fn last_error(operation: &str) -> AppError {
    let code = unsafe { windows::Win32::Foundation::GetLastError() }.0;
    format!("{operation}: Win32 error {code}").into()
}

pub trait Context<T> {
    fn context(self, message: &'static str) -> Result<T>;
}

impl<T> Context<T> for windows::core::Result<T> {
    fn context(self, message: &'static str) -> Result<T> {
        self.map_err(|error| windows_error(message, error).into())
    }
}

impl<T> Context<T> for Option<T> {
    fn context(self, message: &'static str) -> Result<T> {
        self.ok_or(Cow::Borrowed(message))
    }
}
