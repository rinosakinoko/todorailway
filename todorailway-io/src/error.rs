use thiserror::Error;

#[derive(Debug, Error)]

pub enum IoError {
    #[error("Broken data detected (details: {details})")]
    BrokenDataDetected {
        details: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },

    #[error("Storage format is not supported.")]
    UnsupportedStorageFormat {
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("Internal error, source: {source}")]
    Internal {
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}
