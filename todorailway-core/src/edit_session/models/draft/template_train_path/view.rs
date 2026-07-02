use chrono::TimeDelta;
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftId, DraftVersionId, TemplateTrainPathId, TrainType};

use crate::edit_session::models::draft::template_train_path::for_edit::{
    DraftTemplateBuffer, DraftTemplateSegment, DraftTemplateTimelineElement, DraftTemplateTrainPath,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathView {
    pub train_path_id: Option<TemplateTrainPathId>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTemplateTimelineElementView>,
}
impl From<&DraftTemplateTrainPath> for DraftTemplateTrainPathView {
    fn from(train_path: &DraftTemplateTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            draft_id: train_path.draft_id(),
            draft_version: train_path.draft_version(),
            name: train_path.name().map(|n| n.to_string()),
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
pub struct DraftTemplateTimelineElementView(
    pub DraftTemplateSegmentView,
    pub DraftTemplateBufferView,
);
impl From<DraftTemplateTimelineElement> for DraftTemplateTimelineElementView {
    fn from(element: DraftTemplateTimelineElement) -> Self {
        Self(
            element.segment().clone().into(),
            element.buffer().clone().into(),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateSegmentView {
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

impl From<DraftTemplateSegment> for DraftTemplateSegmentView {
    fn from(segment: DraftTemplateSegment) -> Self {
        Self {
            name: segment.name().map(|n| n.to_string()),
            note: segment.note().map(|n| n.to_string()),
            duration: segment.duration(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateBufferView {
    pub name: Option<String>,
    pub duration: TimeDelta,
}

impl From<DraftTemplateBuffer> for DraftTemplateBufferView {
    fn from(buffer: DraftTemplateBuffer) -> Self {
        Self {
            name: buffer.name().map(|n| n.to_string()),
            duration: buffer.duration(),
        }
    }
}
