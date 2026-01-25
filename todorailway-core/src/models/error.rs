use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "type", content = "message")]
pub enum ModelConstructError {
    #[error("Schedule `{}` has no staffs.", schedule_name)]
    EmptySchedule { schedule_name: String },

    #[error("Staff `{}` has no segments.", staff_name)]
    EmptyStaff { staff_name: String },

    #[error("it starts {}, but ends {}.", start, end)]
    InvalidTimeRange {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error("prev one ends at {}, but next one starts at {}", prev_end, next_start)]
    NotConsistentTimeline {
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },
    #[error("Other error: {0}")]
    Other(String),

    #[error("Unknown error")]
    Unknown,
}
