use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftId, DraftVersionId, TemplateTrainPathId, TrainType};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathView {
    pub train_path_id: TemplateTrainPathId,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTemplateTimelineElementView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementView(
    pub DraftTemplateSegmentView,
    pub DraftTemplateBufferView,
);

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateSegmentView {
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateBufferView {
    pub name: Option<String>,
    pub duration: TimeDelta,
}
