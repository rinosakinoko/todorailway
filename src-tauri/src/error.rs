use thiserror::Error;
use todorailway_contracts::ApiError;
use todorailway_engine::EngineError;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub(crate) enum BackendError {
    #[error("Store Actor not found, details. Store Actor might be crashed. details: {details}")]
    StoreActorNotFound { details: String },

    #[error("Engine Actor not found. Engine Actor might be crashed. details: {details}")]
    EngineActorNotFound { details: String },

    #[error("Internal error during setup, details: {details}")]
    Setup { details: String },

    #[error(transparent)]
    Engine(#[from] EngineError),
}

// ガチの仮実装。
impl From<BackendError> for ApiError {
    fn from(error: BackendError) -> Self {
        match error {
            BackendError::StoreActorNotFound { details } => ApiError::Internal {
                message: "Store Actor not found. Store Actor might be crashed.".to_string(),
                details: Some(details),
            },
            BackendError::EngineActorNotFound { details } => ApiError::Internal {
                message: "Engine Actor not found. Engine Actor might be crashed.".to_string(),
                details: Some(details),
            },
            BackendError::Setup { details } => ApiError::Internal {
                message: "Internal error during setup.".to_string(),
                details: Some(details),
            },
            BackendError::Engine(e) => match e {
                EngineError::Core(e) => {}
                EngineError::InvalidSequence(e) => {}
                EngineError::Io(e) => {}
                EngineError::InvalidSequence(e) => {}
                EngineError::Unimplemented { details } => {}
            },
        }
    }
}
