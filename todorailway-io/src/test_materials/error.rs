use thiserror::Error;

use crate::IoError;

type SourceError = dyn std::error::Error + Send + Sync + 'static;

#[derive(Debug, Error)]
pub enum IoTestError {
    #[error("assertion failed (details: {details})")]
    AssertionFailed {
        details: String,
        #[source]
        source: Option<Box<SourceError>>,
    },

    #[error("precondition not met (details: {details})")]
    PreconditionNotMet {
        details: String,
        #[source]
        source: Option<Box<SourceError>>,
    },

    #[error(transparent)]
    IoError(#[from] IoError),
}
