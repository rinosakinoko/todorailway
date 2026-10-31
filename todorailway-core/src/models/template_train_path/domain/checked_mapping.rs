use nonempty_collections::NEVec;
use todorailway_types::{TemplateTrainPathId, TrainType};

use crate::models::PositiveTimeDelta;

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateTrainPathMapping {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: NEVec<CheckedTemplateTimelineElementMapping>,
    pub cached_duration: PositiveTimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateTimelineElementMapping {
    pub name: String,
    pub note: Option<String>,
    pub segment: PositiveTimeDelta,
    pub buffer: PositiveTimeDelta,
}
