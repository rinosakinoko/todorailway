use serde::Serialize;
use thiserror::Error;
use todorailway_core::error::CoreError;
use ts_rs::TS;

#[derive(Debug, Serialize, TS, Error)]
#[serde(
    tag = "todorailway_app_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
#[ts(export, export_to = "../../src/bindings/error.ts")]
pub enum AppError {
    // TODO: ネストがキモいので後で修正
    #[error(transparent)]
    CoreError(#[from] CoreError),

    #[error("train dispatcher is not set.")]
    TrainDispatcherNotSet,

    #[error("train dispatcher is already set.")]
    TrainDispatcherAlreadySet,
}
