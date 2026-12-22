use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{message}")]
pub struct ConfigParseError {
    message: String,
}

impl ConfigParseError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn prepend_path(self, path: impl AsRef<Path>) -> Self {
        Self { message: format!("{}: {}", path.as_ref().display(), self.message) }
    }
}
