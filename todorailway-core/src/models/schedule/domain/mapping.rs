use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId, TrainType};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleMapping {
    pub key: ScheduleKey,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub start_time: DateTime<Utc>,
    pub train_paths: Vec<TrainPathMapping>,
    pub tasks: Vec<TaskMapping>,
    pub cached_duration: TimeDelta,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrainPathMapping {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TimelineElementMapping>,
    pub interval_from_previous: Option<TimeDelta>,
    pub cached_duration: TimeDelta,
    pub cached_start_time: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimelineElementMapping {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskMapping {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
}
