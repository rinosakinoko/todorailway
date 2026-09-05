use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DatabaseCommand {
    FetchScheduleList,
    FetchTemplateScheduleList,
    DeleteTemplateSchedule { schedule_id: Uuid },
    FetchTemplateTrainPathList,
    DeleteTemplateTrainPath { path_id: Uuid },
}

impl DatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            DatabaseCommand::FetchScheduleList => "fetchScheduleList",
            DatabaseCommand::FetchTemplateScheduleList => "fetchTemplateScheduleList",
            DatabaseCommand::DeleteTemplateSchedule { .. } => "deleteTemplateSchedule",
            DatabaseCommand::FetchTemplateTrainPathList => "fetchTemplateTrainPathList",
            DatabaseCommand::DeleteTemplateTrainPath { .. } => "deleteTemplateTrainPath",
        }
    }
}
