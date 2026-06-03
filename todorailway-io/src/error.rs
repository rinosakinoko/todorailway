use thiserror::Error;

type SourceError = dyn std::error::Error + Send + Sync + 'static;

#[derive(Debug, Error)]

pub enum IoError {
    #[error("Broken data detected (details: {details})")]
    BrokenDataDetected {
        details: String,
        #[source]
        source: Option<Box<SourceError>>,
    },

    #[error("Storage format is not supported.")]
    UnsupportedStorageFormat(#[source] Box<SourceError>),

    #[error("save failed")]
    SaveFailed(#[source] Box<SourceError>),

    #[error("load failed")]
    LoadFailed(#[source] Box<SourceError>),

    #[error("Internal error")]
    Internal(#[source] Box<SourceError>),
}
