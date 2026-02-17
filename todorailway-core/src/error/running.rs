use serde::Serialize;
use thiserror::Error;

/// lib.rsレベルの運行中に発するエラー
#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RunningError {
    #[error("No train_dispatcher is set.")]
    TrainDispatcherNotSet,

    #[error("Failed to lock mutex(train_dispatcher).")]
    FailedToLockMutex,
}
