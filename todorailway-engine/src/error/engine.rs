use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_engine_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum EngineError {
    #[error("Dispatch actor not found. This means the session is already ended.")]
    DispatchActorNotFound,

    #[error("Store actor not found. This means the session is already ended.")]
    StoreActorNotFound,

    #[error("Validation failed, details: {details}")]
    Validation { details: String },

    #[error("I/O error, details: {details}")]
    Io { details: String },

    #[error("Internal error, details: {details}")]
    Internal { details: String },

    #[error("Invalid session for the requested operation.")]
    InvalidSession,
}

impl From<EngineError> for ApiError {
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::Validation { details } => ApiError::InvalidInput {
                message: "不正な形式です。".to_string(),
                details: Some(details),
            },
            EngineError::DispatchActorNotFound => ApiError::Internal {
                message: "指定されたセッションが見つかりません。".to_string(),
                details: Some(
                    "Dispatch actor not found. This means the session is already ended."
                        .to_string(),
                ),
            },
            EngineError::Io { details } => ApiError::Io {
                message: details.clone(),
                details: Some(details),
            },
            EngineError::Internal { details } => ApiError::Internal {
                message: "エンジン内部でエラーが発生しました。".to_string(),
                details: Some(details),
            },
            EngineError::StoreActorNotFound => ApiError::Internal {
                message: "指定されたセッションが見つかりません。".to_string(),
                details: Some(
                    "Store actor not found. This means the session is already ended.".to_string(),
                ),
            },
            EngineError::InvalidSession => ApiError::Internal {
                message: "セッションが無効です。".to_string(),
                details: Some("Invalid session for the requested operation.".to_string()),
            },
        }
    }
}
