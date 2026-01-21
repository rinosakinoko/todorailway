use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum CoreError {
    #[error("Could not prepare data set: {0}")]
    FailedToPrepareActiveData(String),

    #[error("Could not parse JSON data: {0}")]
    JsonParse(String),

    #[error("Data not found: {0}")]
    DataNotFound(String),

    #[error("Other error: {0}")]
    Other(String),

    #[error("Unknown error")]
    Unknown,
}

impl From<serde_json::Error> for CoreError {
    fn from(err: serde_json::Error) -> Self {
        CoreError::JsonParse(err.to_string())
    }
}
