use crate::{logic::error::ProcessError, models::error::ModelConstructError};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum CoreError {
    #[error(transparent)]
    ModelConstructError(#[from] ModelConstructError),

    #[error(transparent)]
    ProcessError(#[from] ProcessError),

    #[error("OtherError: {0}")]
    Other(String),

    #[error("UnknownError")]
    Unknown,
}
