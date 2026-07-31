use chrono::{NaiveTime, TimeDelta};
use serde::{Deserialize, Serialize};

use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeForDraftView {
    TrainPath(Uuid),
    DeletedTrainPath(Uuid),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleView {
    pub schedule_id: Option<Uuid>,
    pub draft_id: Uuid,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<NaiveTime>,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftView>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub enum DraftTemplateScheduleWarning {
    NotNamed,
    EmptySchedule,
    DeletedTrainPath,
    InvalidScheduleDuration,
    SpaceTimeNotPositive,
    WithoutStartTime,
}
