use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValidatedModelError {
    #[error(transparent)]
    ValidationError(#[from] ValidationError),

    #[error(transparent)]
    NotFoundInScheduleError(#[from] NotFoundInScheduleError),
}

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]

pub enum ValidationError {
    #[error("Schedule `{key}` has no train_paths.")]
    EmptySchedule { name: String, key: ScheduleKey },

    #[error("TrainPath `{}` has no segments.", name)]
    EmptyTrainPath { name: String, id: TrainPathId },

    #[error("invalid timerange: it starts {}, but ends {}.", start, end)]
    InvalidTimeRange {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error(
        "prev train_path `{}` ends at {}, but next train_path `{}` starts at {}",
        prev_path_id,
        prev_end,
        next_path_id,
        next_start
    )]
    NotConsistentSchedule {
        prev_path_id: TrainPathId,
        next_path_id: TrainPathId,
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },

    #[error(
        "prev segment `{}` ends at {}, but next segment `{}` starts at {}",
        prev_id,
        prev_end,
        next_id,
        next_start
    )]
    NotConsistentTrainPath {
        prev_id: TimelineElementId,
        next_id: TimelineElementId,
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },

    #[error("Buffer is needed between segments `{}` and `{}`.", prev_id, next_id)]
    BufferNeededBetweenSegments {
        prev_id: TimelineElementId,
        next_id: TimelineElementId,
    },

    #[error(
        "schedule `{}` is too long: the difference between the start and end time of the
        schedule must be in 24 hours, but it starts at {} and ends at {}",
        key,
        start,
        end
    )]
    TooLongSchedule {
        key: ScheduleKey,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error(
        "task `{}` has an invalid segment_id: the segment_id (`{}`) does NOT exist.",
        id,
        segment_id
    )]
    TaskHasInvalidSegmentId {
        id: TaskId,
        segment_id: TimelineElementId,
    },
}

#[derive(Debug, Error, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotFoundInScheduleError {
    #[error("train_path with id `{path_id}` is not found in the schedule.")]
    TrainPath { path_id: TrainPathId },

    #[error("timeline_element with id `{element_id}` is not found in the schedule.")]
    TimelineElement { element_id: TimelineElementId },

    #[error("task with id `{task_id}` is not found in the schedule.")]
    Task { task_id: TaskId },
}
