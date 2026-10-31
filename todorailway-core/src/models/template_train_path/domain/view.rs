use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{TemplateTrainPathId, TrainType};

use crate::models::{
    CoreModelError, TemplateTimelineElement, TemplateTimelineElementRestoreMap, TemplateTrainPath,
    TemplateTrainPathRestoreMap,
};
#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateTrainPathView {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementView>,
    pub cached_duration: TimeDelta,
}
impl TryFrom<TemplateTrainPathRestoreMap> for TemplateTrainPathView {
    type Error = CoreModelError;
    fn try_from(element: TemplateTrainPathRestoreMap) -> Result<Self, Self::Error> {
        Ok(TemplateTrainPath::try_from(element)?.into())
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateTimelineElementView {
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}

impl TryFrom<TemplateTimelineElementRestoreMap> for TemplateTimelineElementView {
    type Error = CoreModelError;
    fn try_from(element: TemplateTimelineElementRestoreMap) -> Result<Self, Self::Error> {
        Ok(TemplateTimelineElement::try_from(element)?.into())
    }
}
