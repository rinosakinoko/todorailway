use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_engine_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum EngineError {
    // todo: edit用にCoreのうちValidationだけ切り出しています。ただし、errorとしてではなく、warningに近い形で返却したほうがいい気がする。まあedit実装時にまた考えること。
    #[error("Validation failed, details: {details}")]
    Validation { details: String },

    #[error("I/O error, details: {details}")]
    Io { details: String },

    #[error("Internal error, details: {details}")]
    Internal { details: String },

    #[error("Invalid session for the requested operation, details: {details}")]
    InvalidSession { details: String },
}

impl From<EngineError> for ApiError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::Validation { details } => ApiError::InvalidInput {
                message: "不正な形式です。".to_string(),
                details: Some(details),
            },
            EngineError::Io { details } => ApiError::Io {
                message: details.clone(),
                details: Some(details),
            },
            EngineError::Internal { details } => ApiError::Internal {
                message: "エンジン内部でエラーが発生しました。".to_string(),
                details: Some(details),
            },
            EngineError::InvalidSession { details } => ApiError::Internal {
                message: "セッションが無効です。".to_string(),
                details: Some(details),
            },
        }
    }
}
