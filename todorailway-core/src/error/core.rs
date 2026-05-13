use serde::Serialize;
use thiserror::Error;

use crate::error::{
    DispatcherError, PersistenceError, RunningError, ScheduleError, SessionError, StatusError,
    ValidationError,
};

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_core_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum CoreError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    DispatcherError(#[from] DispatcherError),

    #[error(transparent)]
    RunningError(#[from] RunningError),

    #[error(transparent)]
    ScheduleError(#[from] ScheduleError),

    #[error(transparent)]
    StatusError(#[from] StatusError),

    #[error(transparent)]
    PersistenceError(#[from] PersistenceError),

    #[error(transparent)]
    SessionError(#[from] SessionError),
}
