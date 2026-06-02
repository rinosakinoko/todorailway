use thiserror::Error;

use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId};

use crate::models::validated::ValidationError;

#[derive(Debug, Error)]
pub enum DispatchError {
    #[error(transparent)]
    InvariantViolated(#[from] InvariantViolatedError),

    #[error(transparent)]
    BrokenRestoreTriplet(#[from] BrokenRestoreTripletError),

    #[error("Command `{}` is not supported in this state: `{}`.", command, status)]
    NotSupportedCommand { command: String, status: String },
}

#[derive(Debug, Error)]
pub enum InvariantViolatedError {
    #[error("No train_path with the id `{path_id}` found.")]
    TrainPathRefBroken { path_id: TrainPathId },

    #[error("No timeline_element with the id `{element_id}` found.")]
    TimelineElementRefBroken { element_id: TimelineElementId },

    #[error(" `{}` is not found", task_id)]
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
    #[error("Schedule key inconsistency detected. Dispatcher schedule key: `{}`, Schedule schedule key: `{}`, Actual data schedule key: `{}`", dispatcher_schedule_key, schedule_schedule_key, actual_schedule_key)]
    InconsistentScheduleKey {
        dispatcher_schedule_key: ScheduleKey,
        schedule_schedule_key: ScheduleKey,
        actual_schedule_key: ScheduleKey,
    },

    #[error("Snapshot and actual data inconsistency detected. {details}")]
    InconsistentSnapshotAndActual { details: String },

    #[error("Actual data has broken task_id reference: `{task_id}`")]
    CoreActualDataHasBrokenTaskIdRef { task_id: TaskId },

    #[error("Actual data has broken timeline_element_id reference: `{element_id}`")]
    CoreActualDataHasBrokenTimelineElementIdRef { element_id: TimelineElementId },

    #[error("Snapshot has broken train_path_id reference: `{path_id}`")]
    SnapshotHasBrokenTrainPathIdRef { path_id: TrainPathId },

    #[error("Snapshot has broken timeline_element_id reference: `{element_id}`")]
    SnapshotHasBrokenTimelineElementIdRef { element_id: TimelineElementId },

    #[error("Snapshot has already finished timeline element: `{element_id}`")]
    SnapshotHasAlreadyFinishedTimelineElement { element_id: TimelineElementId },
}
