use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;
use todorailway_core::error::CoreError;
use todorailway_io::error::IoError;

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_app_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub(crate) enum AppError {
    // TODO: ネストがキモいので後で修正
    #[error(transparent)]
    CoreError(#[from] CoreError),

    #[error(transparent)]
    IoError(#[from] IoError),

    #[error("train dispatcher is not set.")]
    TrainDispatcherNotSet,

    #[error("train dispatcher is already set.")]
    TrainDispatcherAlreadySet,
}

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::CoreError(e) => core_to_api(e),
            AppError::TrainDispatcherNotSet => ApiError::InvalidState {
                message: "ディスパッチャーが設定されていません。".to_string(),
                details: None,
            },
            AppError::TrainDispatcherAlreadySet => ApiError::InvalidState {
                message: "ディスパッチャーは既に設定されています。".to_string(),
                details: None,
            },
            AppError::IoError(e) => ApiError::Internal {
                message: "I/Oエラーが発生しました。".to_string(),
                details: Some(e.to_string()),
            },
        }
    }
}

pub(crate) fn core_to_api(error: CoreError) -> ApiError {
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
