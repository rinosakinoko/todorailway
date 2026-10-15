use chrono::NaiveTime;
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
pub struct TemplateScheduleList {
    pub template_schedules: Vec<TemplateScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TemplateScheduleSummary {
    pub template_schedule_id: Uuid,
    pub name: String,
    pub start_time: NaiveTime,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TemplateTrainPathList {
    pub template_train_paths: Vec<TemplateTrainPathSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct TemplateTrainPathSummary {
    pub template_train_path_id: Uuid,
    pub name: String,
    pub train_type: TrainType,
    pub cached_duration_sec: SecDelta,
}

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
pub struct DraftTemplateScheduleList {
    pub draft_template_schedules: Vec<DraftTemplateScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleSummary {
    pub draft_template_schedule_id: Uuid,
    pub template_schedule_id_source: Uuid,
    pub name: String,
    pub start_time: NaiveTime,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathList {
    pub draft_template_train_paths: Vec<DraftTemplateTrainPathSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateTrainPathSummary {
    pub draft_template_train_path_id: Uuid,
    pub template_train_path_id_source: Uuid,
    pub name: String,
    pub train_type: TrainType,
}
