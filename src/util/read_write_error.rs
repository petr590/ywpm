use std::{io, string::FromUtf8Error};
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{self:?}")]
pub enum ReadWriteError {
    Io(io::Error),
    FromUtf8(FromUtf8Error),
    InvalidResponse(String),
    EmptyPackage,
}