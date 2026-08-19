use crate::SecDelta;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleView {
    pub schedule_key: (Uuid, u64),
    pub draft_id: Uuid,
    pub name: Option<String>,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: DateTime<Utc>,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeView>,
    pub tasks: Vec<DraftTaskView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftScheduleWarning {
    NotNamed,
    WithoutStartTime,
    EmptySchedule,
    SpaceTimeNotPositive {
        index: usize,
    },
    TrainPath {
        index: usize,
        details: Vec<DraftTrainPathWarning>,
    },
    Task {
        index: usize,
        details: Vec<DraftTaskWarning>,
    },
    TaskHasInvalidSegmentId {
        index: usize,
    },
    InvalidScheduleDuration,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTrainPathOrSpaceTimeView {
    TrainPath { view: DraftTrainPathView },
    SpaceTime { duration_sec: SecDelta },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTrainPathView {
    pub train_path_id: Uuid,
    pub name: Option<String>,
    pub train_type: Option<TrainType>,
    pub timeline_elements: Vec<DraftTimelineElementView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    EmptyTrainPath,
    TimelineElement {
        index: usize,
        details: Vec<DraftTimelineElementWarning>,
    },
    InvalidTotalDuration,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTimelineElementView {
    pub id: Uuid,
    pub name: Option<String>,
    pub note: Option<String>,
    pub segment_sec: SecDelta,
    pub buffer_sec: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTimelineElementWarning {
    NotNamed,
    InvalidSegmentDuration,
    InvalidBufferDuration,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTaskView {
    pub id: Uuid,
    pub title: Option<String>,
    pub note: Option<String>,
    pub element_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTaskWarning {
    NotTitled,
}
