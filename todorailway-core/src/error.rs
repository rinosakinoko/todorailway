use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum CoreError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    ProcessError(#[from] ProcessError),

    #[error(transparent)]
    RunningError(#[from] RunningError),

    #[error("OtherError: {0}")]
    Other(String),

    #[error("UnknownError")]
    Unknown,
}

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum ValidationError {
    #[error("Schedule `{}` has no train_paths.", name)]
    EmptySchedule { name: String },

    #[error("TrainPath `{}` has no segments.", name)]
    EmptyTrainPath { name: String },

    #[error("it starts {}, but ends {}.", start, end)]
    InvalidTimeRange {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error(
        "prev train_path ends at {}, but next train_path starts at {}",
        prev_end,
        next_start
    )]
    NotConsistentSchedule {
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },

    #[error(
        "prev segment ends at {}, but next segment starts at {}",
        prev_end,
        next_start
    )]
    NotConsistentTrainPath {
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },

    #[error(
        "schedule must be in 24 hours, but it starts at {} and ends at {}",
        start,
        end
    )]
    TooLongSchedule {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error("Other error: {0}")]
    Other(String),

    #[error("Unknown error")]
    Unknown,
}

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum ProcessError {
    #[error("Could not parse JSON data: {0}")]
    JsonParse(String),

    #[error("Other error: {0}")]
    Other(String),

    #[error("Unknown error")]
    Unknown,
}

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum RunningError {
    #[error(
        "Cannot start next element because previos element `{}` is still running",
        element_id
    )]
    PreviosElementStillRunning { element_id: Uuid },

    #[error("Other error: {0}")]
    Other(String),

    #[error("Unknown error")]
    Unknown,
}

impl From<serde_json::Error> for ProcessError {
    fn from(err: serde_json::Error) -> Self {
        ProcessError::JsonParse(err.to_string())
    }
}
