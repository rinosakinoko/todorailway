use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId, TrainType};
use uuid::Uuid;

use crate::models::{
    DraftTemplateTimelineElement, DraftTemplateTimelineElementMapping, DraftTemplateTrainPath,
    DraftTemplateTrainPathMapping,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathView {
    pub id_source: TemplateTrainPathId,
    pub draft_id: DraftTemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTemplateTimelineElementView>,
}

impl From<DraftTemplateTrainPathMapping> for DraftTemplateTrainPathView {
    fn from(mapping: DraftTemplateTrainPathMapping) -> Self {
        let train_path = &DraftTemplateTrainPath::from(mapping);
        train_path.into()
    }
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

impl From<DraftTemplateTimelineElementMapping> for DraftTemplateTimelineElementView {
    fn from(element: DraftTemplateTimelineElementMapping) -> Self {
        let elem = &DraftTemplateTimelineElement::from(element);
        elem.into()
    }
}
