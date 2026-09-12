use crate::SecDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathView {
    pub train_path_id: Uuid,
    pub draft_id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTemplateTimelineElementView>,
}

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
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementView {
    pub id_key: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub segment_sec: SecDelta,
    pub buffer_sec: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTemplateTimelineElementWarning {
    InvalidSegmentDuration,
    InvalidBufferDuration,
}
