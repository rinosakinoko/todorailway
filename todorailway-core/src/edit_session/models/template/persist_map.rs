use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{TemplateScheduleId, TemplateTrainPathId, TrainType};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateSchedulePersistMap {
    pub id: TemplateScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimePersistMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TemplateTrainPathOrSpaceTimePersistMap {
    TrainPath(TemplateTrainPathPersistMap),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateTrainPathPersistMap {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementPersistMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateTimelineElementPersistMap(
    pub TemplateSegmentPersistMap,
    pub TemplateBufferPersistMap,
);

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateSegmentPersistMap {
    pub name: String,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateBufferPersistMap {
    pub name: Option<String>,
    pub duration: TimeDelta,
}
