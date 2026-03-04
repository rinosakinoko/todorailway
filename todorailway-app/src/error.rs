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

impl From<CoreError> for ApiError {
    fn from(error: CoreError) -> Self {
        match error {
            CoreError::ValidationError(e) => ApiError::InvalidInput {
                message: "不正な形式です。".to_string(),
                details: Some(e.to_string()),
            },

            CoreError::DispatcherError(e) => ApiError::InvalidState {
                message: "現在の状態では、指定された操作を実行できません。".to_string(),
                details: Some(e.to_string()),
            },

            CoreError::ScheduleError(e) => ApiError::NotFound {
                message: "指定されたスケジュールなどが見つかりません。".to_string(),
                details: Some(e.to_string()),
            },
            other => ApiError::Internal {
                message: "内部エラーが発生しました。".to_string(),
                details: Some(other.to_string()),
            },
        }
    }
}
