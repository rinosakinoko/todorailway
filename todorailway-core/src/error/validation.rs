use chrono::{DateTime, Utc};
use serde::Serialize;
use thiserror::Error;

use crate::models::id::TimelineElementId;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ValidationError {
    #[error("Invalid JSON: {message}")]
    InvalidJson { message: String },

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

    #[error("Buffer is needed between segments({} and {}).", prev_id, next_id)]
    BufferNeededBetweenSegments {
        prev_id: TimelineElementId,
        next_id: TimelineElementId,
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

    #[error("segment_id the task has (`{segment_id}`) does NOT exist.")]
    TaskHasInvalidSegmentId { segment_id: TimelineElementId },
}
