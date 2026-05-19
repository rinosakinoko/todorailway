use thiserror::Error;

#[derive(Debug, Error)]

pub enum IoError {
    #[error("Internal error, details: {details}")]
    Internal { details: String },
}
