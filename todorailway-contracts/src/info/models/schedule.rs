use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

use crate::{SecDelta, SerializableUtc};

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleList {
    pub schedules: Vec<ScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleSummary {
    pub schedule_id: Uuid,
    pub version: u64,
    pub is_archived: bool,
    pub name: String,
    pub start_time: SerializableUtc,
    pub cached_duration_sec: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ScheduleView {
    pub schedule_id: Uuid,
    pub version: u64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub start_time: SerializableUtc,
    pub train_paths: Vec<TrainPathView>,
    pub tasks: Vec<TaskView>,
    pub cached_duration_sec: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathView {
    pub id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<TimelineElementView>,
    pub interval_from_previous: Option<SecDelta>,
    pub cached_duration_sec: SecDelta,
    pub cached_start_time: SerializableUtc,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TimelineElementView {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub segment_sec: SecDelta,
    pub buffer_sec: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TaskView {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<Uuid>,
}
