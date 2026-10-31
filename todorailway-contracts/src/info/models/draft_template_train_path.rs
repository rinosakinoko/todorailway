use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

use crate::SecDelta;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathList {
    pub draft_template_train_paths: Vec<DraftTemplateTrainPathSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathSummary {
    pub draft_template_train_path_id: Uuid,
    pub template_train_path_id_source: Uuid,
    pub name: String,
    pub train_type: TrainType,
}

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
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementView {
    pub id_key: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub segment_sec: SecDelta,
    pub buffer_sec: SecDelta,
}
