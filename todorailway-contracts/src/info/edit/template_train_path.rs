use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTemplateTrainPathWarning {
    EmptyTrainPath,
    InvalidTotalDuration,
    TimelineElement {
        id_key: Uuid,
        details: Vec<DraftTemplateTimelineElementWarning>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTemplateTimelineElementWarning {
    InvalidSegmentDuration,
    InvalidBufferDuration,
}
