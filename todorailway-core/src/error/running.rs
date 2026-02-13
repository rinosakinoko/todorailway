use serde::Serialize;
use thiserror::Error;
#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RunningError {
    #[error("train_dispatcher is not initialized.")]
    NotInitializedTrainDispatcher,

    #[error("No train_dispatcher is set.")]
    TrainDispatcherNotSet,

    #[error("Failed to lock mutex(train_dispatcher).")]
    FailedToLockMutex,
}
