use chrono::{DateTime, Utc};
use nonempty_collections::NEVec;
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId, TrainType};

use crate::models::PositiveTimeDelta;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckedScheduleMapping {
    pub key: ScheduleKey,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub start_time: DateTime<Utc>,
    pub train_paths: NEVec<CheckedTrainPathMapping>,
    pub tasks: Vec<CheckedTaskMapping>,
    pub cached_duration: PositiveTimeDelta,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckedTrainPathMapping {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: NEVec<CheckedTimelineElementMapping>,
    pub interval_from_previous: Option<PositiveTimeDelta>,
    pub cached_duration: PositiveTimeDelta,
    pub cached_start_time: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckedTimelineElementMapping {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub segment: PositiveTimeDelta,
    pub buffer: PositiveTimeDelta,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CheckedTaskMapping {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<TimelineElementId>,
}
