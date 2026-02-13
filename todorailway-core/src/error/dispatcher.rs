use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DispatcherError {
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
