use thiserror::Error;

use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

use crate::models::CoreModelError;

#[derive(Debug, Error)]
pub enum CoreDispatchError {
    #[error(transparent)]
    InvalidOperation(#[from] InvalidOperationError),

    #[error(transparent)]
    Restore(#[from] SessionRestoreError),

    #[error(transparent)]
    InvariantViolated(#[from] InvariantViolatedError),

    #[error("initialization error: {0}")]
    Initization(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),

    #[error(transparent)]
    Inspection(#[from] InspectionBrokenRefError),
}
impl From<CoreModelError> for CoreDispatchError {
    fn from(err: CoreModelError) -> Self {
        Self::Initization(Box::new(err))
    }
}

#[derive(Debug, Error)]
pub enum InvariantViolatedError {
    #[error("train path reference is broken")]
    TrainPathRefBroken { path_id: TrainPathId },

    #[error("timeline element reference is broken")]
    TimelineElementRefBroken { element_id: TimelineElementId },

    #[error("task reference is broken")]
    TaskRefBroken { task_id: TaskId },

    #[error("Invalid dispatcher state: {details}")]
    InvalidDispatcherState { details: String },
}

#[derive(Debug, Error)]
pub enum SessionRestoreError {
    #[error("schedule key inconsistency detected")]
    InconsistentScheduleKey {
        schedule_key: ScheduleKey,
        executuon_schedule_key: ScheduleKey,
    },

    #[error("train path reference is invalid")]
    InvalidTrainPathRef { train_path_id: TrainPathId },

    #[error("timeline element reference is invalid")]
    InvalidTimelineElementRef {
        timeline_element_id: TimelineElementId,
    },

    #[error("task reference is invalid")]
    InvalidTaskRef { task_id: TaskId },
}

#[derive(Debug, Error)]
pub enum InspectionBrokenRefError {
    #[error("train path reference is broken")]
    TrainPath { path_id: TrainPathId },

    #[error("timeline element reference is broken")]
    TimelineElement { element_id: TimelineElementId },

    #[error("task reference is broken")]
    Task { task_id: TaskId },
}

#[derive(Debug, Error)]
pub enum InvalidOperationError {
    #[error("already finished. Cannot apply any commands anymore.")]
    AlreadyFinished,

    #[error("Time Consistency Violation: {details}")]
    TimeConsistencyViolation { details: String },

    #[error("task complete is not allowed in this state: {details}")]
    TaskCompleteNotAllowedInThisState { details: String },
}
