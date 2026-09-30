use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftTemplateTrainPathId, TemplateTrainPathId, TrainType};

use crate::edit_session::{TemplateTimelineElementRestoreMap, TemplateTrainPathRestoreMap};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathMapping {
    pub id_source: TemplateTrainPathId,
    pub draft_id: DraftTemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTemplateTimelineElementMapping>,
}
impl From<TemplateTrainPathRestoreMap> for DraftTemplateTrainPathMapping {
    fn from(train_path: TemplateTrainPathRestoreMap) -> Self {
        Self {
            id_source: train_path.id,
            draft_id: DraftTemplateTrainPathId::new_v4(),
            name: train_path.name,
            train_type: train_path.train_type,
            timeline_elements: train_path
                .timeline_elements
                .into_iter()
                .map(DraftTemplateTimelineElementMapping::from)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementMapping {
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
impl From<TemplateTimelineElementRestoreMap> for DraftTemplateTimelineElementMapping {
    fn from(timeline_element: TemplateTimelineElementRestoreMap) -> Self {
        Self {
            name: timeline_element.name,
            note: timeline_element.note,
            segment: timeline_element.segment,
            buffer: timeline_element.buffer,
        }
    }
}
