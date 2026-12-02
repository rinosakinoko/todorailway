use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftScheduleWarning {
    EmptySchedule,
    InvalidSpaceTime {
        behind_path_id: Uuid,
    },
    TrainPath {
        id: Uuid,
        details: Vec<DraftTrainPathWarning>,
    },
    Task {
        id: Uuid,
        details: Vec<DraftTaskWarning>,
    },
    InvalidScheduleDuration,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTrainPathWarning {
    EmptyTrainPath,
    TimelineElement {
        id: Uuid,
        details: Vec<DraftTimelineElementWarning>,
    },
    InvalidTotalDuration,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTimelineElementWarning {
    InvalidSegmentDuration,
    InvalidBufferDuration,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTaskWarning {
    HasInvalidElementId,
}
