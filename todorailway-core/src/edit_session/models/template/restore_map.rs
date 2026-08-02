use chrono::{NaiveTime, TimeDelta};

use serde::{Deserialize, Serialize};
use todorailway_types::{TemplateScheduleId, TemplateTrainPathId, TrainType};

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateScheduleRestoreMap {
    pub id: TemplateScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeRestoreMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub enum TemplateTrainPathOrSpaceTimeRestoreMap {
    TrainPath(TemplateTrainPathRestoreMap),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateTrainPathRestoreMap {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TemplateTimelineElementRestoreMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateTimelineElementRestoreMap {
    pub name: String,
    pub note: Option<String>,
    pub segment: TimeDelta,
    pub buffer: TimeDelta,
}
