use thiserror::Error;
use todorailway_contracts::ApiError;
use todorailway_engine::{EngineError, EngineErrorKind};

#[derive(Debug, Error)]
pub(crate) enum BackendError {
    #[error("Engine is unavailable. Engine might be crashed")]
    EngineUnavailable(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),

    #[error("Internal error during setup")]
    Setup(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),

    #[error(transparent)]
    Engine(#[from] EngineError),
}

impl BackendError {
    pub(crate) fn kind(&self) -> &str {
        match self {
            Self::Setup { .. } => "setup_failed",
            Self::EngineUnavailable { .. } => "engine_unavailable",
            Self::Engine(e) => e.kind.as_str(),
        }
    }
    pub(crate) fn op(&self) -> &str {
        match self {
            Self::Setup { .. } => "setup",
            Self::EngineUnavailable { .. } => "engine_access",
            Self::Engine(e) => e.op.as_str(),
        }
    }
}

impl From<BackendError> for ApiError {
    fn from(error: BackendError) -> Self {
        match error {
            BackendError::EngineUnavailable(e) => ApiError::Internal {
                message: "Engine is unavailable.".to_string(),
                details: e.to_string().into(),
            },
            BackendError::Setup(e) => ApiError::SetupFailed {
                message: "Internal error during setup.".to_string(),
                details: e.to_string().into(),
            },
            BackendError::Engine(e) => engine_into_api_error(e),
        }
    }
}

fn engine_into_api_error(e: EngineError) -> ApiError {
    match e.kind {
        EngineErrorKind::InvariantViolated => panic!("Invariant violated: {}", e.source),

        EngineErrorKind::Io => ApiError::Io {
            message: "IO error occurred in engine.".to_string(),
            details: Some(e.to_string()),
        },
        EngineErrorKind::Validation => ApiError::Validation {
            message: "Validation error occurred in engine.".to_string(),
            details: Some(e.to_string()),
        },
        EngineErrorKind::InvalidOperation => ApiError::InvalidSequence {
            message: "Invalid sequence error occurred in engine.".to_string(),
            details: Some(e.to_string()),
        },
        kind => ApiError::Internal {
            message: format!("Engine error occurred. kind: {:?}", kind),
            details: Some(e.to_string()),
        },
    }
}
