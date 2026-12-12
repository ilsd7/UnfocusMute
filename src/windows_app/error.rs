use std::borrow::Cow;
use std::fmt;

pub type Result<T> = std::result::Result<T, AppError>;

pub type AppError = Cow<'static, str>;

#[cold]
fn context_error(message: &'static str, error: &dyn fmt::Display) -> AppError {
    format!("{message}: {error}").into()
}

pub trait Context<T> {
    fn context(self, message: &'static str) -> Result<T>;
}

impl<T, E> Context<T> for std::result::Result<T, E>
where
    E: fmt::Display,
{
    fn context(self, message: &'static str) -> Result<T> {
        self.map_err(|error| context_error(message, &error))
    }
}

impl<T> Context<T> for Option<T> {
    fn context(self, message: &'static str) -> Result<T> {
        self.ok_or(Cow::Borrowed(message))
    }
}
