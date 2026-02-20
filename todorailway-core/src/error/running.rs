use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

/// lib.rsレベルの運行中に発するエラー
#[derive(Debug, Serialize, Error, TS)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/error.ts")]
pub enum RunningError {
    #[error("No train_dispatcher is set.")]
    TrainDispatcherNotSet,

    #[error("Failed to lock mutex(train_dispatcher).")]
    FailedToLockMutex,
}
