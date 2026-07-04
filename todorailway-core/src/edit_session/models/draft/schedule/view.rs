use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    DraftId, DraftVersionId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    TrainType,
};

use crate::edit_session::models::draft::schedule::{
    for_edit::{
        DraftBuffer, DraftSegment, DraftTask, DraftTimelineElement, DraftTrainPath,
        DraftTrainPathOrSpaceTime,
    },
    DraftSchedule,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleView {
    pub schedule_key: (ScheduleId, ScheduleVersionId),
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: Option<DateTime<Utc>>,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeView>,
    pub tasks: Vec<DraftTaskView>,
}
impl From<&DraftSchedule> for DraftScheduleView {
    fn from(value: &DraftSchedule) -> Self {
        Self {
            schedule_key: value.schedule_key(),
            draft_id: value.draft_id(),
            draft_version: value.draft_version(),
            name: value.name().map(|n| n.to_string()),
            note: value.note().map(|n| n.to_string()),
            is_archived: value.is_archived(),
            start_time: value.start_time(),
            train_paths: value
                .train_paths()
                .map(DraftTrainPathOrSpaceTimeView::from)
                .collect(),
            tasks: value.tasks().map(DraftTaskView::from).collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DraftTrainPathOrSpaceTimeView {
    TrainPath(DraftTrainPathView),
    SpaceTime(TimeDelta),
}
impl From<&DraftTrainPathOrSpaceTime> for DraftTrainPathOrSpaceTimeView {
    fn from(value: &DraftTrainPathOrSpaceTime) -> Self {
        match value {
            DraftTrainPathOrSpaceTime::TrainPath(train_path) => {
                DraftTrainPathOrSpaceTimeView::TrainPath(DraftTrainPathView::from(train_path))
            }
            DraftTrainPathOrSpaceTime::SpaceTime(duration) => {
                DraftTrainPathOrSpaceTimeView::SpaceTime(*duration)
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTrainPathView {
    pub train_path_id: TrainPathId,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTimelineElementView>,
}
impl From<&DraftTrainPath> for DraftTrainPathView {
    fn from(train_path: &DraftTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            draft_id: train_path.draft_id(),
            draft_version: train_path.draft_version(),
            name: train_path.name().map(|n| n.to_string()),
            train_type: train_path.train_type().cloned(),
            timeline_elements: train_path
                .timeline_elements()
                .map(DraftTimelineElementView::from)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTimelineElementView(pub DraftSegmentView, pub DraftBufferView);
impl From<&DraftTimelineElement> for DraftTimelineElementView {
    fn from(timeline_element: &DraftTimelineElement) -> Self {
        Self(
            DraftSegmentView::from(timeline_element.segment()),
            DraftBufferView::from(timeline_element.buffer()),
        )
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftSegmentView {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: TimeDelta,
}
impl From<&DraftSegment> for DraftSegmentView {
    fn from(buffer: &DraftSegment) -> Self {
        Self {
            id: buffer.id(),
            name: buffer.name().map(|n| n.to_string()),
            note: buffer.note().map(|n| n.to_string()),
            duration: buffer.duration(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftBufferView {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub duration: TimeDelta,
}
impl From<&DraftBuffer> for DraftBufferView {
    fn from(buffer: &DraftBuffer) -> Self {
        Self {
            id: buffer.id(),
            name: buffer.name().map(|n| n.to_string()),
            duration: buffer.duration(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTaskView {
    pub id: TaskId,
    pub title: Option<String>,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
}
impl From<&DraftTask> for DraftTaskView {
    fn from(task: &DraftTask) -> Self {
        Self {
            id: task.id(),
            title: task.title().map(|t| t.to_string()),
            note: task.note().map(|n| n.to_string()),
            segment_id: task.segment_id().cloned(),
        }
    }
}
