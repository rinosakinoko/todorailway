use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId, TrainType};

use crate::models::{
    CoreRestoreError, Schedule, ScheduleMapping, Task, TaskMapping, TimelineElement,
    TimelineElementMapping, TrainPath, TrainPathMapping,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleView {
    pub key: ScheduleKey,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub start_time: DateTime<Utc>,
    pub train_paths: Vec<TrainPathView>,
    pub tasks: Vec<TaskView>,
    pub cached_duration: TimeDelta,
}
impl TryFrom<ScheduleMapping> for ScheduleView {
    type Error = CoreRestoreError;
    fn try_from(mapping: ScheduleMapping) -> Result<Self, Self::Error> {
        Ok(Schedule::try_from(mapping)?.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainPathView {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TimelineElementView>,
    pub interval_from_previous: Option<TimeDelta>,
    pub cached_duration: TimeDelta,
    pub cached_start_time: DateTime<Utc>,
}
impl TryFrom<TrainPathMapping> for TrainPathView {
    type Error = CoreRestoreError;
    fn try_from(mapping: TrainPathMapping) -> Result<Self, Self::Error> {
        Ok(TrainPath::try_from(mapping)?.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineElementView {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}

impl TryFrom<TimelineElementMapping> for TimelineElementView {
    type Error = CoreRestoreError;
    fn try_from(mapping: TimelineElementMapping) -> Result<Self, Self::Error> {
        Ok(TimelineElement::try_from(mapping)?.into())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
}

impl TryFrom<TaskMapping> for TaskView {
    type Error = CoreRestoreError;
    fn try_from(mapping: TaskMapping) -> Result<Self, Self::Error> {
        Ok(Task::try_from(mapping)?.into())
    }
}
