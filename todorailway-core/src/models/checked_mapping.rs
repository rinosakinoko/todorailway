use chrono::{DateTime, Utc};
use nonempty_collections::NEVec;
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId, TrainType};

use crate::models::PositiveTimeDelta;

#[derive(Debug, Clone)]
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
#[derive(Debug, Clone)]
pub(crate) struct CheckedTrainPathMapping {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: NEVec<CheckedTimelineElementMapping>,
    pub interval_from_previous: Option<PositiveTimeDelta>,
    pub cached_duration: PositiveTimeDelta,
}

#[derive(Debug, Clone)]
pub(crate) struct CheckedTimelineElementMapping(
    pub CheckedSegmentMapping,
    pub CheckedBufferMapping,
);
#[derive(Debug, Clone)]
pub(crate) struct CheckedSegmentMapping {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub duration: PositiveTimeDelta,
}

#[derive(Debug, Clone)]
pub(crate) struct CheckedBufferMapping {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub duration: PositiveTimeDelta,
}

#[derive(Debug, Clone)]
pub(crate) struct CheckedTaskMapping {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
}
