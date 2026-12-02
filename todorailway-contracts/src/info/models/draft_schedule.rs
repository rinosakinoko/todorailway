use serde::{Deserialize, Serialize};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

use crate::{SecDelta, SerializableUtc};

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleList {
    pub draft_schedules: Vec<DraftScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleSummary {
    pub draft_schedule_id: Uuid,
    pub schedule_id_source: Uuid,
    pub version: u64,
    pub name: String,
    pub start_time: SerializableUtc,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftScheduleView {
    pub schedule_key: (Uuid, u64),
    pub draft_id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: SerializableUtc,
    pub train_paths: Vec<DraftTrainPathOrSpaceTimeView>,
    pub tasks: Vec<DraftTaskView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTrainPathOrSpaceTimeView {
    TrainPath {
        view: DraftTrainPathView,
    },
    SpaceTime {
        duration_sec: SecDelta,
        id_key: Uuid,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTrainPathView {
    pub train_path_id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub timeline_elements: Vec<DraftTimelineElementView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTimelineElementView {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub segment_sec: SecDelta,
    pub buffer_sec: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTaskView {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
    pub element_id: Option<Uuid>,
}
