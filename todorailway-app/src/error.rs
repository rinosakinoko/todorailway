use serde::Serialize;
use thiserror::Error;
use todorailway_core::error::CoreError;

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_app_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum AppError {
    // TODO: ネストがキモいので後で修正
    #[error(transparent)]
    CoreError(#[from] CoreError),

    #[error("train dispatcher is not set.")]
    TrainDispatcherNotSet,

    #[error("train dispatcher is already set.")]
    TrainDispatcherAlreadySet,
}
