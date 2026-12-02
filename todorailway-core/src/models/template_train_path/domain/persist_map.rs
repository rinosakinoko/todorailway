use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{TemplateTrainPathId, TrainType};

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateTrainPathPersistMap {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementPersistMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateTimelineElementPersistMap {
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
