use thiserror::Error;

#[derive(Debug, Error)]

pub(crate) enum TauriError {
    #[error("Store Actor not found, details. Store Actor might be crashed. details: {details}")]
    StoreActorNotFound { details: String },

    #[error("Engine Actor not found. Engine Actor might be crashed. details: {details}")]
    EngineActorNotFound { details: String },

    #[error("Internal error during setup, details: {details}")]
    Setup { details: String },
}
