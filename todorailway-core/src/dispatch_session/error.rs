use thiserror::Error;

use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

use crate::models::RestoreError;

#[derive(Debug, Error)]
pub enum CoreDispatchError {
    #[error(transparent)]
    InvalidOperation(#[from] InvalidOperationError),

    #[error(transparent)]
    Restore(#[from] BrokenRestoreTripletError),

    #[error(transparent)]
    InvariantViolated(#[from] InvariantViolatedError),

    #[error("initialization error: {0}")]
    Initization(#[source] Box<dyn std::error::Error + Send + Sync + 'static>),

    #[error(transparent)]
    BrokenRef(#[from] BrokenRefError),
}
impl From<RestoreError> for CoreDispatchError {
    fn from(err: RestoreError) -> Self {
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

    #[error("Invalid actual data: {details}")]
    InvalidCoreActualData {
        details: String,
        #[source]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
}

#[derive(Debug, Error)]
pub enum BrokenRestoreTripletError {
    #[error("schedule key inconsistency detected")]
    InconsistentScheduleKey {
        dispatcher_schedule_key: ScheduleKey,
        schedule_schedule_key: ScheduleKey,
        actual_schedule_key: ScheduleKey,
    },

    #[error("Snapshot and actual data inconsistency detected. {details}")]
    InconsistentSnapshotAndActual { details: String },

    #[error("Actual data has broken task_id reference")]
    CoreActualDataHasBrokenTaskIdRef { task_id: TaskId },

    #[error("Actual data has broken timeline_element_id reference")]
    CoreActualDataHasBrokenTimelineElementIdRef { element_id: TimelineElementId },

    #[error("Snapshot has broken train_path_id reference")]
    SnapshotHasBrokenTrainPathIdRef { path_id: TrainPathId },

    #[error("Snapshot has broken timeline_element_id reference")]
    SnapshotHasBrokenTimelineElementIdRef { element_id: TimelineElementId },

    #[error("Snapshot has already finished timeline element")]
    SnapshotHasAlreadyFinishedTimelineElement { element_id: TimelineElementId },
}

#[derive(Debug, Error)]
pub enum BrokenRefError {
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
}
