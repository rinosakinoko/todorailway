use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftId, DraftVersionId, TemplateTrainPathId, TrainType};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathMapping {
    pub train_path_id: TemplateTrainPathId,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTemplateTimelineElementMapping>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementMapping(
    pub DraftTemplateSegmentMapping,
    pub DraftTemplateBufferMapping,
);

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateSegmentMapping {
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateBufferMapping {
    pub name: Option<String>,
    pub duration: TimeDelta,
}
