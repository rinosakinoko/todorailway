use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    DraftScheduleId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    TrainType,
};
use uuid::Uuid;

use crate::models::{
    DraftSchedule, DraftScheduleMapping, DraftTask, DraftTaskMapping, DraftTimelineElement,
    DraftTimelineElementMapping, DraftTrainPath, DraftTrainPathMapping, DraftTrainPathOrSpaceTime,
    DraftTrainPathOrSpaceTimeMapping,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleView {
    pub key_source: (ScheduleId, ScheduleVersionId),
    pub draft_id: DraftScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: DateTime<Utc>,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeView>,
    pub tasks: Vec<DraftTaskView>,
}
impl From<&DraftSchedule> for DraftScheduleView {
    fn from(value: &DraftSchedule) -> Self {
        Self {
            key_source: value.key_source(),
            draft_id: value.draft_id(),
            name: value.name().to_string(),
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

impl From<DraftScheduleMapping> for DraftScheduleView {
    fn from(value: DraftScheduleMapping) -> Self {
        (&DraftSchedule::restore(value)).into()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum DraftTrainPathOrSpaceTimeView {
    TrainPath(DraftTrainPathView),
    SpaceTime { duration: TimeDelta, id_key: Uuid },
}
impl From<&DraftTrainPathOrSpaceTime> for DraftTrainPathOrSpaceTimeView {
    fn from(value: &DraftTrainPathOrSpaceTime) -> Self {
        match value {
            DraftTrainPathOrSpaceTime::TrainPath(train_path) => {
                DraftTrainPathOrSpaceTimeView::TrainPath(DraftTrainPathView::from(train_path))
            }
            DraftTrainPathOrSpaceTime::SpaceTime { duration, id_key } => {
                DraftTrainPathOrSpaceTimeView::SpaceTime {
                    duration: *duration,
                    id_key: *id_key,
                }
            }
        }
    }
}
impl From<DraftTrainPathOrSpaceTimeMapping> for DraftTrainPathOrSpaceTimeView {
    fn from(value: DraftTrainPathOrSpaceTimeMapping) -> Self {
        (&DraftTrainPathOrSpaceTime::restore(value)).into()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTrainPathView {
    pub train_path_id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTimelineElementView>,
}
impl From<&DraftTrainPath> for DraftTrainPathView {
    fn from(train_path: &DraftTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            name: train_path.name().to_string(),
            train_type: train_path.train_type().clone(),
            timeline_elements: train_path
                .timeline_elements()
                .map(DraftTimelineElementView::from)
                .collect(),
        }
    }
}

impl From<DraftTrainPathMapping> for DraftTrainPathView {
    fn from(train_path_mapping: DraftTrainPathMapping) -> Self {
        (&DraftTrainPath::restore(train_path_mapping)).into()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTimelineElementView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
impl From<&DraftTimelineElement> for DraftTimelineElementView {
    fn from(timeline_element: &DraftTimelineElement) -> Self {
        Self {
            id: timeline_element.id(),
            name: timeline_element.name().to_string(),
            note: timeline_element.note().map(|s| s.to_string()),
            segment: timeline_element.segment(),
            buffer: timeline_element.buffer(),
        }
    }
}

impl From<DraftTimelineElementMapping> for DraftTimelineElementView {
    fn from(timeline_element_mapping: DraftTimelineElementMapping) -> Self {
        (&DraftTimelineElement::restore(timeline_element_mapping)).into()
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTaskView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
}
impl From<&DraftTask> for DraftTaskView {
    fn from(task: &DraftTask) -> Self {
        Self {
            id: task.id(),
            title: task.title().to_string(),
            note: task.note().map(|n| n.to_string()),
            element_id: task.element_id().cloned(),
        }
    }
}
impl From<DraftTaskMapping> for DraftTaskView {
    fn from(task_mapping: DraftTaskMapping) -> Self {
        (&DraftTask::restore(task_mapping)).into()
    }
}
