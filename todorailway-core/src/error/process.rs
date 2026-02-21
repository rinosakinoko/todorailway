use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;

#[derive(Debug, Serialize, Error, TS)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/error.ts")]
pub enum ProcessError {
    #[error("Could not parse JSON data: {0}")]
    JsonParse(String),
}

impl From<serde_json::Error> for ProcessError {
    fn from(err: serde_json::Error) -> Self {
        ProcessError::JsonParse(err.to_string())
    }
}
