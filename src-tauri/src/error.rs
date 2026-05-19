use serde::Serialize;
use thiserror::Error;
use todorailway_engine::EngineError;

#[derive(Debug, Serialize, Error)]
#[serde(
    tag = "todorailway_tauri_error_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub(crate) enum TauriError {
    #[error("Dispatch Actor not found, details: {details}")]
    DispatchActorNotFound { details: String },

    #[error("Store Actor not found, details: {details}")]
    StoreActorNotFound { details: String },
}

impl TauriError {
    pub(crate) fn dispatch_actor_not_found_engine(details: String) -> Self {
        TauriError::DispatchActorNotFound { details }
    }

    pub(crate) fn store_actor_not_found_io(details: String) -> Self {
        TauriError::StoreActorNotFound { details }
    }
}

impl From<TauriError> for EngineError {
    fn from(error: TauriError) -> Self {
        match error {
            TauriError::DispatchActorNotFound { details } => EngineError::Internal {
                details: format!("Dispatch actor not found: {}", details),
            },
            TauriError::StoreActorNotFound { details } => EngineError::Internal {
                details: format!("Store actor not found: {}", details),
            },
        }
    }
}
