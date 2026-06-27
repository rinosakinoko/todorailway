use chrono::Duration;
use serde::{Deserialize, Serialize};
use todorailway_types::{TemplateTrainPathId, TrainType};

use crate::models::draft::{
    template_train_path::{
        DraftTemplateBuffer, DraftTemplateSegment, DraftTemplateTimelineElement,
        DraftTemplateTrainPath,
    },
    DraftId, DraftVersionId,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathMapping {
    pub train_path_id: Option<TemplateTrainPathId>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTemplateTimelineElementMapping>,
}
impl From<DraftTemplateTrainPath> for DraftTemplateTrainPathMapping {
    fn from(train_path: DraftTemplateTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            draft_id: train_path.draft_id(),
            draft_version: train_path.draft_version(),
            name: train_path.name().cloned(),
            train_type: train_path.train_type().cloned(),
            timeline_elements: train_path
                .timeline_elements()
                .cloned()
                .map(Into::into)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTimelineElementMapping(
    pub DraftTemplateSegmentMapping,
    pub DraftTemplateBufferMapping,
);
impl From<DraftTemplateTimelineElement> for DraftTemplateTimelineElementMapping {
    fn from(element: DraftTemplateTimelineElement) -> Self {
        Self(
            element.segment().clone().into(),
            element.buffer().clone().into(),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateSegmentMapping {
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: Duration,
}

impl From<DraftTemplateSegment> for DraftTemplateSegmentMapping {
    fn from(segment: DraftTemplateSegment) -> Self {
        Self {
            name: segment.name().cloned(),
            note: segment.note().cloned(),
            duration: segment.duration(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateBufferMapping {
    pub name: Option<String>,
    pub duration: Duration,
}

impl From<DraftTemplateBuffer> for DraftTemplateBufferMapping {
    fn from(buffer: DraftTemplateBuffer) -> Self {
        Self {
            name: buffer.name().cloned(),
            duration: buffer.duration(),
        }
    }
}
