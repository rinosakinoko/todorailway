use chrono::{NaiveTime, TimeDelta};

use todorailway_types::{TemplateScheduleId, TemplateTrainPathId, TrainType};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateScheduleRestoreMap {
    pub id: TemplateScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeRestoreMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TemplateTrainPathOrSpaceTimeRestoreMap {
    TrainPath(TemplateTrainPathRestoreMap),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateTrainPathRestoreMap {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementRestoreMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateTimelineElementRestoreMap(
    pub TemplateSegmentRestoreMap,
    pub TemplateBufferRestoreMap,
);

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateSegmentRestoreMap {
    pub name: String,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct TemplateBufferRestoreMap {
    pub name: Option<String>,
    pub duration: TimeDelta,
}
