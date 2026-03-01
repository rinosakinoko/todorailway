use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;

use crate::error::{
    DispatcherError, ProcessError, RunningError, ScheduleError, StatusError, ValidationError,
};

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_core_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum CoreError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    ProcessError(#[from] ProcessError),

    #[error(transparent)]
    DispatcherError(#[from] DispatcherError),

    #[error(transparent)]
    RunningError(#[from] RunningError),

    #[error(transparent)]
    ScheduleError(#[from] ScheduleError),

    #[error(transparent)]
    StatusError(#[from] StatusError),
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
