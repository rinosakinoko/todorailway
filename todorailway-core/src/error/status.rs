use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StatusError {
    #[error("This segment has already completed.")]
    AlreadyCompletedSegment,
    #[error("This segment has already canceled.")]
    CanceledSegment,

    #[error("This task has already completed.")]
    AlreadyCompletedTask,
    #[error("This task has already canceled.")]
    CanceledTask,
}
