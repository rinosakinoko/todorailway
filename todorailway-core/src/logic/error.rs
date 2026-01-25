use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum ProcessError {
    #[error("Schedule `{}` has no staffs.", schedule_name)]
    EmptySchedule { schedule_name: String },

    #[error("Staff `{}` has no segments.", staff_name)]
    EmptyStaff { staff_name: String },
    #[error("it starts {}, but ends {} at `{}`.", start, end, id)]
    InvalidTimeRange {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        id: Uuid,
    },

    #[error(
        "prev one({2}) ends at {0}, but next one({1}) starts at {3}",
        prev_end,
        next_start,
        prev_id,
        next_id
    )]
    NotConsistentTimeline {
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
        prev_id: Uuid,
        next_id: Uuid,
    },

    #[error("Could not parse JSON data: {0}")]
    JsonParse(String),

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
