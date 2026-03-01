use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;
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

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::CoreError(e) => e.into(),
            AppError::TrainDispatcherNotSet => ApiError::InvalidState {
                message: "ディスパッチャーが設定されていません。".to_string(),
                details: None,
            },
            AppError::TrainDispatcherAlreadySet => ApiError::InvalidState {
                message: "ディスパッチャーは既に設定されています。".to_string(),
                details: None,
            },
        }
    }
}
