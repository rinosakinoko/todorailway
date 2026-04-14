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

    #[error("No previous train_path found.")]
    PreviousTrainPathNotFound,

    #[error("No train_path set now.")]
    NoTrainPathSet,

    #[error("No train_path left now.")]
    AllTheTrainPathIsGone,

    // elem系
    #[error(
        "Cannot start next element because previos element `{}` is still running",
        element_id
    )]
    PreviosElementStillRunning { element_id: Uuid },

    #[error("No previous element found.")]
    PreviousElementNotFound,

    #[error("No elements running now.")]
    NoElementsRunning,

    #[error("No timeline_element left now.")]
    AllTheTimelineElementIsGone,

    #[error("Cannot find the next train_path to start.状態遷移中の可能性もあります。しばらくしてやり直してください。")]
    NextTrainPathNotFound,
}
