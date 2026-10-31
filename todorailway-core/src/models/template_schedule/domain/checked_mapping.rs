use chrono::NaiveTime;
use nonempty_collections::NEVec;
use todorailway_types::TemplateScheduleId;

use crate::models::{PositiveTimeDelta, TemplateTrainPath};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateScheduleMapping {
    pub id: TemplateScheduleId,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: NEVec<CheckedTemplateTrainPathOrSpaceTimeMapping>,
    pub cached_duration: PositiveTimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum CheckedTemplateTrainPathOrSpaceTimeMapping {
    TrainPath(TemplateTrainPath),
    SpaceTime(PositiveTimeDelta),
}
