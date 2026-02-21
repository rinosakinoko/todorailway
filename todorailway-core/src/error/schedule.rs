use serde::Serialize;
use thiserror::Error;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Error, TS)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(export, export_to = "../../src/bindings/error.ts")]
pub enum ScheduleError {
    #[error("No train_path with the id `{path_id}` found.")]
    TrainPathNotFound { path_id: Uuid },

    #[error("No train_path is planned for now.")]
    NoTrainPathPlannedForNow,

    #[error("No timeline_element with the id `{element_id}` found.")]
    TimelineElementNotFound { element_id: Uuid },
}
