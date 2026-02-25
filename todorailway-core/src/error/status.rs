use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Serialize, Error, TS)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/error.ts")]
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
