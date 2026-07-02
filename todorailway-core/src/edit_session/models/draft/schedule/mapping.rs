use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    DraftId, DraftVersionId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    TrainType,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftScheduleMapping {
    pub schedule_key: Option<(ScheduleId, ScheduleVersionId)>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: Option<DateTime<Utc>>,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeMapping>,
    pub tasks: Vec<DraftTaskMapping>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
pub(crate) enum DraftTrainPathOrSpaceTimeMapping {
    TrainPath(DraftTrainPathMapping),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftTrainPathMapping {
    pub train_path_id: Option<TrainPathId>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTimelineElementMapping>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftTimelineElementMapping(pub DraftSegmentMapping, pub DraftBufferMapping);

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftSegmentMapping {
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftBufferMapping {
    pub name: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftTaskMapping {
    pub id: Option<TaskId>,
    pub title: Option<String>,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
}
