use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    DraftId, DraftVersionId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    TrainType,
};

use crate::{
    edit_session::models::draft::schedule::{
        for_edit::{DraftTask, DraftTimelineElement, DraftTrainPath, DraftTrainPathOrSpaceTime},
        DraftSchedule,
    },
    models::{ScheduleMapping, TaskMapping, TimelineElementMapping, TrainPathMapping},
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleMapping {
    pub schedule_key: (ScheduleId, ScheduleVersionId),
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: DateTime<Utc>,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeMapping>,
    pub tasks: Vec<DraftTaskMapping>,
}
impl From<&DraftSchedule> for DraftScheduleMapping {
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
                .map(DraftTrainPathOrSpaceTimeMapping::from)
                .collect(),
            tasks: value.tasks().map(DraftTaskMapping::from).collect(),
        }
    }
}
impl DraftScheduleMapping {
    pub(crate) fn from_domain_with_version_incremention(schedule: ScheduleMapping) -> Self {
        let new_key = (*schedule.key.id(), schedule.key.version().increment());

        let train_paths = {
            type P = DraftTrainPathOrSpaceTimeMapping;
            let mut train_paths = Vec::new();

            for p in schedule.train_paths {
                if let Some(interval) = p.interval_from_previous {
                    train_paths.push(P::SpaceTime(interval));
                }
                train_paths.push(P::TrainPath(p.into()));
            }

            train_paths
        };

        Self {
            schedule_key: new_key,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: Some(schedule.name.to_string()),
            note: schedule.note.map(|n| n.to_string()),
            is_archived: Some(schedule.is_archived),
            start_time: schedule.start_time,
            train_paths,
            tasks: schedule.tasks.into_iter().map(Into::into).collect(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
pub enum DraftTrainPathOrSpaceTimeMapping {
    TrainPath(DraftTrainPathMapping),
    SpaceTime(TimeDelta),
}
impl From<&DraftTrainPathOrSpaceTime> for DraftTrainPathOrSpaceTimeMapping {
    fn from(value: &DraftTrainPathOrSpaceTime) -> Self {
        match value {
            DraftTrainPathOrSpaceTime::TrainPath(train_path) => {
                DraftTrainPathOrSpaceTimeMapping::TrainPath(DraftTrainPathMapping::from(train_path))
            }
            DraftTrainPathOrSpaceTime::SpaceTime(duration) => {
                DraftTrainPathOrSpaceTimeMapping::SpaceTime(*duration)
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTrainPathMapping {
    pub train_path_id: TrainPathId,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTimelineElementMapping>,
}
impl From<&DraftTrainPath> for DraftTrainPathMapping {
    fn from(train_path: &DraftTrainPath) -> Self {
        Self {
            train_path_id: train_path.train_path_id(),
            draft_id: train_path.draft_id(),
            draft_version: train_path.draft_version(),
            name: train_path.name().map(|n| n.to_string()),
            train_type: train_path.train_type().cloned(),
            timeline_elements: train_path
                .timeline_elements()
                .map(DraftTimelineElementMapping::from)
                .collect(),
        }
    }
}
impl From<TrainPathMapping> for DraftTrainPathMapping {
    fn from(train_path_mapping: TrainPathMapping) -> Self {
        Self {
            train_path_id: train_path_mapping.id,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: Some(train_path_mapping.name),
            train_type: Some(train_path_mapping.train_type),
            timeline_elements: train_path_mapping
                .timeline_elements
                .into_iter()
                .map(DraftTimelineElementMapping::from)
                .collect(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTimelineElementMapping {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
impl From<&DraftTimelineElement> for DraftTimelineElementMapping {
    fn from(timeline_element: &DraftTimelineElement) -> Self {
        Self {
            id: timeline_element.id(),
            name: timeline_element.name().map(|s| s.to_string()),
            note: timeline_element.note().map(|s| s.to_string()),
            segment: timeline_element.segment(),
            buffer: timeline_element.buffer(),
        }
    }
}
impl From<TimelineElementMapping> for DraftTimelineElementMapping {
    fn from(timeline_element_mapping: TimelineElementMapping) -> Self {
        Self {
            id: timeline_element_mapping.id,
            name: Some(timeline_element_mapping.name),
            note: timeline_element_mapping.note,
            segment: timeline_element_mapping.segment,
            buffer: timeline_element_mapping.buffer,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTaskMapping {
    pub id: TaskId,
    pub title: Option<String>,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
}
impl From<&DraftTask> for DraftTaskMapping {
    fn from(task: &DraftTask) -> Self {
        Self {
            id: task.id(),
            title: task.title().map(|t| t.to_string()),
            note: task.note().map(|n| n.to_string()),
            element_id: task.element_id().cloned(),
        }
    }
}
impl From<TaskMapping> for DraftTaskMapping {
    fn from(task_mapping: TaskMapping) -> Self {
        Self {
            id: task_mapping.id,
            title: Some(task_mapping.title),
            note: task_mapping.note,
            element_id: task_mapping.element_id,
        }
    }
}
