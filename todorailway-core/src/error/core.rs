use serde::Serialize;
use thiserror::Error;

use crate::error::{ProcessError, RunningError, ValidationError};

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum CoreError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    ProcessError(#[from] ProcessError),

    #[error(transparent)]
    RunningError(#[from] RunningError),

    #[error("OtherError: {0}")]
    Other(String),

    #[error("UnknownError")]
    Unknown,
}
