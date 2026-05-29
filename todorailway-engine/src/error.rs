use serde::{Deserialize, Serialize};
use thiserror::Error;
use todorailway_contracts::ApiError;
use todorailway_core::{CoreError, dispatch_session::DispatchError, models::ValidatedModelError};
use todorailway_io::IoError;

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EngineError {
    #[error(transparent)]
    Core(#[from] CoreError),

    #[error(transparent)]
    Io(#[from] IoError),

    #[error("Internal error, details: {details}")]
    Internal { details: String },

    #[error(transparent)]
    InvalidSequence(#[from] InvalidSequenceError),
}

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvalidSequenceError {
    #[error("Another session already exists")]
    AnotherSessionAlreadyExists,

    #[error("Session does not exist")]
    SessionDoesNotExist,

    #[error("Invalid session, details: {details}")]
    InvalidSession { details: String },
}

impl From<EngineError> for ApiError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::Core(e) => core_to_api_error(e),
            EngineError::Io(e) => ApiError::Io {
                message: "I/O error occurred".to_string(),
                details: Some(e.to_string()),
            },
            EngineError::Internal { details } => ApiError::Internal {
                message: "エンジン内部でエラーが発生しました。".to_string(),
                details: Some(details),
            },
            EngineError::InvalidSequence(e) => ApiError::UnsupportedInput {
                message: "サポートされていない操作です。".to_string(),
                details: Some(e.to_string()),
            },
        }
    }
}

fn core_to_api_error(core_error: CoreError) -> ApiError {
    match core_error {
        CoreError::ValidatedModelError(e) => match e {
            ValidatedModelError::NotFoundInScheduleError(e) => ApiError::NotFound {
                message: "スケジュール内の要素が見つかりませんでした。".to_string(),
                details: Some(e.to_string()),
            },
            ValidatedModelError::ValidationError(e) => ApiError::Validation {
                message: "バリデーションエラーが発生しました。".to_string(),
                details: Some(e.to_string()),
            },
        },
        CoreError::DispatchError(e) => match e {
            DispatchError::NotSupportedCommand { command, status } => ApiError::UnsupportedInput {
                message: format!(
                    "コマンド `{command:?}` は現在のセッションの状態 `{status:?}` ではサポートされていません。"
                ),
                details: None,
            },
            e => ApiError::Internal {
                message: "内部エラー".to_string(),
                details: Some(e.to_string()),
            },
        },
    }
}
