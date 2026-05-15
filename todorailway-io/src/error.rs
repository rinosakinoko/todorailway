use serde::Serialize;
use thiserror::Error;
use todorailway_contracts::ApiError;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "todorailway_io_error_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum IoError {}

impl From<IoError> for ApiError {
    fn from(error: IoError) -> Self {
        match error {}
    }
}
