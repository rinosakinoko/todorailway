use chrono::{NaiveTime, TimeDelta};
use serde::{Deserialize, Serialize};
use todorailway_types::TemplateScheduleId;

use crate::models::TemplateTrainPathPersistMap;

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub struct TemplateSchedulePersistMap {
    pub id: TemplateScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimePersistMap>,
    pub cached_duration: TimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq, Serialize, Deserialize)]
pub enum TemplateTrainPathOrSpaceTimePersistMap {
    TrainPath(TemplateTrainPathPersistMap),
    SpaceTime(TimeDelta),
}
