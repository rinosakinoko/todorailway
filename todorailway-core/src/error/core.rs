use serde::Serialize;
use thiserror::Error;

use crate::error::{DispatcherError, ProcessError, RunningError, ScheduleError, ValidationError};

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum CoreError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    ProcessError(#[from] ProcessError),

    #[error(transparent)]
    DispatcherError(#[from] DispatcherError),

    #[error(transparent)]
    RunningError(#[from] RunningError),

    #[error(transparent)]
    ScheduleError(#[from] ScheduleError),

    #[error("OtherError: {0}")]
    Other(String),

    #[error("UnknownError")]
    Unknown,
}
