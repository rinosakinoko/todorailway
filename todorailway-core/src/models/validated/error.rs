use chrono::{DateTime, Utc};
use thiserror::Error;
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

#[derive(Debug, Error)]

pub enum ValidationError {
    #[error("Schedule `{name}` has no train_paths.")]
    EmptySchedule { name: String, key: ScheduleKey },

    #[error("TrainPath `{name}` has no segments.")]
    EmptyTrainPath { name: String, id: TrainPathId },

    #[error("invalid timerange: it starts {}, but ends {}.", start, end)]
    InvalidTimeRange {
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error("prev train_path ends at {prev_end}, but next train_path starts at {next_start}")]
    NotConsistentSchedule {
        prev_path_id: TrainPathId,
        next_path_id: TrainPathId,
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },

    #[error("prev segment ends at {prev_end}, but next segment starts at {next_start}")]
    NotConsistentTrainPath {
        prev_id: TimelineElementId,
        next_id: TimelineElementId,
        prev_end: DateTime<Utc>,
        next_start: DateTime<Utc>,
    },

    #[error("Buffer is needed between segments.")]
    BufferNeededBetweenSegments {
        prev_id: TimelineElementId,
        next_id: TimelineElementId,
    },

    #[error(
        "schedule is too long: the difference between the start and end time of the schedule must be in 24 hours"
    )]
    TooLongSchedule {
        key: ScheduleKey,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
    },

    #[error("task has an invalid segment_id")]
    TaskHasInvalidSegmentId {
        id: TaskId,
        segment_id: TimelineElementId,
    },
}

#[derive(Debug, Error)]
pub enum InvalidIdError {
    #[error("schedule doesn't have train_path with the given id")]
    TrainPath { path_id: TrainPathId },

    #[error("train path doesn't have timeline_element with the given id")]
    TimelineElement { element_id: TimelineElementId },

    #[error("schedule doesn't have task with the given id")]
    Task { task_id: TaskId },
}
