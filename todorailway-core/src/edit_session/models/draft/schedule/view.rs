use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{
    DraftId, DraftVersionId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    TrainType,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftScheduleView {
    pub schedule_key: Option<(ScheduleId, ScheduleVersionId)>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: Option<DateTime<Utc>>,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeView>,
    pub tasks: Vec<DraftTaskView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum DraftTrainPathOrSpaceTimeView {
    TrainPath(DraftTrainPathView),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftTrainPathView {
    pub train_path_id: Option<TrainPathId>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTimelineElementView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftTimelineElementView(pub DraftSegmentView, pub DraftBufferView);

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftSegmentView {
    pub name: Option<String>,
    pub note: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftBufferView {
    pub name: Option<String>,
    pub duration: TimeDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DraftTaskView {
    pub id: Option<TaskId>,
    pub title: Option<String>,
    pub note: Option<String>,
    pub segment_id: Option<TimelineElementId>,
}
