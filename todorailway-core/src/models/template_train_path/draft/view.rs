use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId, TrainType};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathView {
    pub id_source: TemplateTrainPathId,
    pub draft_id: DraftTemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTemplateTimelineElementView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementView {
    pub id_key: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
