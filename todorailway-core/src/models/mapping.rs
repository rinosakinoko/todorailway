use chrono::{DateTime, TimeDelta, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId, TrainPathId, TrainType};

#[derive(Debug, Clone)]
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
#[derive(Debug, Clone)]
pub struct TrainPathMapping {
    pub id: TrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TimelineElementMapping>,
    pub interval_from_previous: Option<TimeDelta>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone)]
pub struct TimelineElementMapping(pub SegmentMapping, pub BufferMapping);
#[derive(Debug, Clone)]
pub struct SegmentMapping {
    pub id: TimelineElementId,
    pub name: String,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Clone)]
pub struct BufferMapping {
    pub id: TimelineElementId,
    pub name: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Clone)]
pub struct TaskMapping {
    pub id: TaskId,
    pub title: String,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
}
