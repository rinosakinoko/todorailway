use serde::Serialize;
use thiserror::Error;

use crate::models::id::{TimelineElementId, TrainPathId};

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScheduleError {
    #[error("No train_path with the id `{path_id}` found.")]
    TrainPathNotFound { path_id: TrainPathId },

    #[error("No train_path is planned for now.")]
    NoTrainPathPlannedForNow,

    #[error("No timeline_element with the id `{element_id}` found.")]
    TimelineElementNotFound { element_id: TimelineElementId },
}
