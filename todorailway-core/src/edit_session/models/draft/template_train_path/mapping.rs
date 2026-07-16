use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId, TrainType};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathMapping {
    pub train_path_id: TemplateTrainPathId,
    pub draft_id: DraftTemplateTrainPathId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTemplateTimelineElementMapping>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementMapping {
    pub name: Option<String>,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
