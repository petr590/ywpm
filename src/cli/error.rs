use thiserror::Error;

#[derive(Debug, Error)]
#[error("{message}")]
pub struct ArgParseError {
    message: String,
}

impl ArgParseError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

#[macro_export]
macro_rules! arg_parse_error_localized {
    ($en_fmt:expr, $ru_fmt:expr $(, $arg:expr)* $(,)?) => {
        crate::cli::ArgParseError::new(crate::format_localized!($en_fmt, $ru_fmt $(, $arg)*))
    };
}
