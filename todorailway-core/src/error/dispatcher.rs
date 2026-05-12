use serde::Serialize;
use thiserror::Error;

use crate::models::id::{TaskId, TimelineElementId, TrainPathId};

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DispatcherError {
    // path系
    #[error(
        "Cannot set the train_path because previos train_path `{}` is still set",
        path_id
    )]
    PreviosTrainPathStillSet { path_id: TrainPathId },

    #[error("No previous or next train_path found.")]
    PreviousOrNextTrainPathNotFound,

    #[error("No train_path set now.")]
    NoTrainPathSet,

    #[error("No train_path left now.")]
    AllTheTrainPathIsGone,

    // elem系
    #[error(
        "Cannot start next element because previos element `{}` is still running",
        element_id
    )]
    PreviosElementStillRunning { element_id: TimelineElementId },

    #[error("No previous element found.")]
    PreviousElementNotFound,

    #[error("No elements running now.")]
    NoElementsRunning,

    #[error("No timeline_element left now.")]
    AllTheTimelineElementIsGone,

    #[error("状態遷移中の状態でデータの読み取りが行われました。しばらくしてやり直してください。{details}")]
    DirtyRead { details: String },

    #[error("Cannot recover the state. {details}")]
    CannotRecoverThisState { details: String },

    #[error("Cannot complete the task because task `{}` is not found", task_id)]
    TaskNotFound { task_id: TaskId },

    #[error("Command is not supported in this state.")]
    CommandIsNotSupportedInThisState,

    #[error("Invariant violated. {details}")]
    InvariantViolated { details: String },
}
