use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::commands::database::command::DatabaseCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DatabaseCommandForm {
    FetchScheduleList {},
    FetchTemplateScheduleList {},
    DeleteTemplateSchedule { schedule_id: Uuid },
    FetchTemplateTrainPathList {},
    DeleteTemplateTrainPath { path_id: Uuid },
}

impl DatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        match self {
            DatabaseCommandForm::FetchScheduleList { .. } => "fetchScheduleList",
            DatabaseCommandForm::FetchTemplateScheduleList { .. } => "fetchTemplateScheduleList",
            DatabaseCommandForm::DeleteTemplateSchedule { .. } => "deleteTemplateSchedule",
            DatabaseCommandForm::FetchTemplateTrainPathList { .. } => "fetchTemplateTrainPathList",
            DatabaseCommandForm::DeleteTemplateTrainPath { .. } => "deleteTemplateTrainPath",
        }
    }
}

impl From<DatabaseCommandForm> for DatabaseCommand {
    fn from(form: DatabaseCommandForm) -> Self {
        match form {
            DatabaseCommandForm::FetchScheduleList { .. } => Self::FetchScheduleList,
            DatabaseCommandForm::FetchTemplateScheduleList { .. } => {
                Self::FetchTemplateScheduleList
            }
            DatabaseCommandForm::DeleteTemplateSchedule { schedule_id } => {
                Self::DeleteTemplateSchedule { schedule_id }
            }
            DatabaseCommandForm::FetchTemplateTrainPathList { .. } => {
                Self::FetchTemplateTrainPathList
            }
            DatabaseCommandForm::DeleteTemplateTrainPath { path_id } => {
                Self::DeleteTemplateTrainPath { path_id }
            }
        }
    }
}
