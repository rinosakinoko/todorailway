use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId, TrainType};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathMapping {
    pub id_source: TemplateTrainPathId,
    pub draft_id: DraftTemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTemplateTimelineElementMapping>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementMapping {
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
