use thiserror::Error;

use todorailway_core::CoreError;
use todorailway_io::IoError;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Core(#[from] CoreError),

    #[error(transparent)]
    Io(#[from] IoError),

    #[error(transparent)]
    InvalidSequence(#[from] InvalidSequenceError),

    #[error("Unimplemented feature, details: {details}")]
    Unimplemented { details: String },
}

#[derive(Debug, Error)]
pub enum InvalidSequenceError {
    #[error("Another session already exists")]
    AnotherSessionAlreadyExists,

    #[error("Session does not exist")]
    SessionDoesNotExist,

    #[error("unexpected session expected: {expected}, found: {found}")]
    UnexpectedSession {
        expected: &'static str,
        found: &'static str,
    },
}
