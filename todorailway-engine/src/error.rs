use thiserror::Error;
use todorailway_contracts::ApiError;
use todorailway_core::CoreError;
use todorailway_io::IoError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Core(#[from] CoreError),

    #[error(transparent)]
    Io(#[from] IoError),

    #[error("Internal error, details: {details}")]
    Internal { details: String },

    #[error("Invalid session for the requested operation, details: {details}")]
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
            EngineError::InvalidSession { details } => ApiError::InvalidSession {
                message: "セッションが無効です。".to_string(),
                details: Some(details),
            },
        }
    }
}

fn core_to_api_error(core_error: CoreError) -> ApiError {
    match core_error {
        CoreError::ValidationError(e) => ApiError::Validation {
            message: "バリデーションエラーが発生しました。".to_string(),
            details: Some(e.to_string()),
        },
        e => ApiError::Domain {
            message: "操作に失敗しました。".to_string(),
            details: Some(e.to_string()),
        },
    }
}
