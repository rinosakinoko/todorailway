use chrono::NaiveTime;
use nonempty_collections::NEVec;
use todorailway_types::{TemplateScheduleId, TemplateTrainPathId, TrainType};

use crate::{edit_session::TemplateTrainPath, models::PositiveTimeDelta};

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

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateTrainPathMapping {
    pub id: TemplateTrainPathId,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: NEVec<CheckedTemplateTimelineElementMapping>,
    pub cached_duration: PositiveTimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateTimelineElementMapping(
    pub CheckedTemplateSegmentMapping,
    pub CheckedTemplateBufferMapping,
);

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateSegmentMapping {
    pub name: String,
    pub note: Option<String>,
    pub duration: PositiveTimeDelta,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct CheckedTemplateBufferMapping {
    pub name: Option<String>,
    pub duration: PositiveTimeDelta,
}
