use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

/// エラーメッセージの中に「動的な値（例：あと5分待ってください）」を含めたい場合は、Rust側から params として数値を返し、フロント側で i18next の補完機能（Interpolation）を使う
#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", content = "params")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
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
    #[error("Schedule `{name}` has no train_paths.")]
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
}

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum ProcessError {
    #[error("Could not parse JSON data: {0}")]
    JsonParse(String),
}

impl From<serde_json::Error> for ProcessError {
    fn from(err: serde_json::Error) -> Self {
        ProcessError::JsonParse(err.to_string())
    }
}

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum RunningError {
    // path系
    #[error(
        "Cannot set the train_path because previos train_path `{}` is still set",
        path_id
    )]
    PreviosTrainPathStillSet { path_id: Uuid },

    #[error("No train_path set now.")]
    NoTrainPathSet,

    #[error("No train_path with the id `{path_id}` found.")]
    TrainPathNotFound { path_id: Uuid },

    #[error("No train_path left now.")]
    AllTheTrainPathIsGone,

    #[error("No train_path is planned for now.")]
    NoTrainPathPlannedForNow,

    // elem系
    #[error(
        "Cannot start next element because previos element `{}` is still running",
        element_id
    )]
    PreviosElementStillRunning { element_id: Uuid },

    #[error("No elements running now.")]
    NoElementsRunning,

    #[error("No timeline_element with the id `{element_id}` found.")]
    TimelineElementNotFound { element_id: Uuid },

    #[error("No timeline_element left now.")]
    AllTheTimelineElementIsGone,
}
