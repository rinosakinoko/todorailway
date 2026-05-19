use thiserror::Error;

#[derive(Debug, Error)]

pub(crate) enum TauriError {
    #[error("Dispatch Actor not found, details: {details}")]
    DispatchActorNotFound { details: String },

    #[error("Store Actor not found, details: {details}")]
    StoreActorNotFound { details: String },

    #[error("Internal error during setup, details: {details}")]
    Setup { details: String },
}
