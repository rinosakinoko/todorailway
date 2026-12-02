use chrono::NaiveTime;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{SecDelta, TemplateTrainPathView};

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
pub struct TemplateScheduleView {
    pub id: Uuid,
    pub name: String,
    pub note: Option<String>,
    pub start_time: NaiveTime,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeView>,
    pub cached_duration: SecDelta,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeView {
    TrainPath(TemplateTrainPathView),
    DeletedTrainPath(Uuid),
    SpaceTime(SecDelta),
}
