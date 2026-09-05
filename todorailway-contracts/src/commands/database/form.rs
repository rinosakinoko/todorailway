use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{
    TemplateTrainPathDatabaseCommand,
    commands::database::command::{ScheduleDatabaseCommand, TemplateScheduleDatabaseCommand},
};

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ScheduleDatabaseCommandForm {
    FetchAllAvailable {},
}

impl ScheduleDatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        ScheduleDatabaseCommand::from(self.clone()).kind_str()
    }
}

impl From<ScheduleDatabaseCommandForm> for ScheduleDatabaseCommand {
    fn from(form: ScheduleDatabaseCommandForm) -> Self {
        match form {
            ScheduleDatabaseCommandForm::FetchAllAvailable {} => Self::FetchAllAvailable,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TemplateScheduleDatabaseCommandForm {
    FetchAll {},
    Delete { schedule_id: String },
}

impl TemplateScheduleDatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        TemplateScheduleDatabaseCommand::from(self.clone()).kind_str()
    }
}

impl From<TemplateScheduleDatabaseCommandForm> for TemplateScheduleDatabaseCommand {
    fn from(form: TemplateScheduleDatabaseCommandForm) -> Self {
        match form {
            TemplateScheduleDatabaseCommandForm::FetchAll {} => Self::FetchAll,
            TemplateScheduleDatabaseCommandForm::Delete { schedule_id } => Self::Delete {
                schedule_id: uuid::Uuid::parse_str(&schedule_id).unwrap(),
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TemplateTrainPathDatabaseCommandForm {
    FetchAll {},
    Delete { path_id: String },
}

impl TemplateTrainPathDatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        TemplateTrainPathDatabaseCommand::from(self.clone()).kind_str()
    }
}

impl From<TemplateTrainPathDatabaseCommandForm> for TemplateTrainPathDatabaseCommand {
    fn from(form: TemplateTrainPathDatabaseCommandForm) -> Self {
        match form {
            TemplateTrainPathDatabaseCommandForm::FetchAll {} => Self::FetchAll,
            TemplateTrainPathDatabaseCommandForm::Delete { path_id } => Self::Delete {
                path_id: uuid::Uuid::parse_str(&path_id).unwrap(),
            },
        }
    }
}
