use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{
    ScheduleExecutionDatabaseCommand, SerializableUtc, TemplateTrainPathDatabaseCommand,
    commands::database::command::{
        DraftScheduleDatabaseCommand, DraftTemplateScheduleDatabaseCommand,
        DraftTemplateTrainPathDatabaseCommand, ScheduleDatabaseCommand,
        TemplateScheduleDatabaseCommand,
    },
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
    Delete { template_schedule_id: String },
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
            TemplateScheduleDatabaseCommandForm::Delete {
                template_schedule_id: schedule_id,
            } => Self::Delete {
                template_schedule_id: uuid::Uuid::parse_str(&schedule_id).unwrap(),
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TemplateTrainPathDatabaseCommandForm {
    FetchAll {},
    Delete { template_train_path_id: String },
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
            TemplateTrainPathDatabaseCommandForm::Delete {
                template_train_path_id: path_id,
            } => Self::Delete {
                template_train_path_id: uuid::Uuid::parse_str(&path_id).unwrap(),
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DraftScheduleDatabaseCommandForm {
    FetchAll {},
    Delete { draft_schedule_id: String },
}

impl DraftScheduleDatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        DraftScheduleDatabaseCommand::from(self.clone()).kind_str()
    }
}

impl From<DraftScheduleDatabaseCommandForm> for DraftScheduleDatabaseCommand {
    fn from(form: DraftScheduleDatabaseCommandForm) -> Self {
        match form {
            DraftScheduleDatabaseCommandForm::FetchAll {} => Self::FetchAll,
            DraftScheduleDatabaseCommandForm::Delete { draft_schedule_id } => Self::Delete {
                draft_schedule_id: uuid::Uuid::parse_str(&draft_schedule_id).unwrap(),
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DraftTemplateScheduleDatabaseCommandForm {
    FetchAll {},
    Delete { draft_template_schedule_id: String },
}

impl DraftTemplateScheduleDatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        DraftTemplateScheduleDatabaseCommand::from(self.clone()).kind_str()
    }
}

impl From<DraftTemplateScheduleDatabaseCommandForm> for DraftTemplateScheduleDatabaseCommand {
    fn from(form: DraftTemplateScheduleDatabaseCommandForm) -> Self {
        match form {
            DraftTemplateScheduleDatabaseCommandForm::FetchAll {} => Self::FetchAll,
            DraftTemplateScheduleDatabaseCommandForm::Delete {
                draft_template_schedule_id,
            } => Self::Delete {
                draft_template_schedule_id: uuid::Uuid::parse_str(&draft_template_schedule_id)
                    .unwrap(),
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DraftTemplateTrainPathDatabaseCommandForm {
    FetchAll {},
    Delete {
        draft_template_train_path_id: String,
    },
}

impl DraftTemplateTrainPathDatabaseCommandForm {
    pub fn kind_str(&self) -> &'static str {
        DraftTemplateTrainPathDatabaseCommand::from(self.clone()).kind_str()
    }
}

impl From<DraftTemplateTrainPathDatabaseCommandForm> for DraftTemplateTrainPathDatabaseCommand {
    fn from(form: DraftTemplateTrainPathDatabaseCommandForm) -> Self {
        match form {
            DraftTemplateTrainPathDatabaseCommandForm::FetchAll {} => Self::FetchAll,
            DraftTemplateTrainPathDatabaseCommandForm::Delete {
                draft_template_train_path_id,
            } => Self::Delete {
                draft_template_train_path_id: uuid::Uuid::parse_str(&draft_template_train_path_id)
                    .unwrap(),
            },
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ScheduleExecutionDatabaseCommandForm {
    Vec {
        search_start: SerializableUtc,
        search_end: SerializableUtc,
    },
    ByExecutionId {
        schedule_execution_id: Uuid,
    },
    ByScheduleId {
        schedule_id: Uuid,
        schedule_version: Option<u64>,
    },
}

impl From<ScheduleExecutionDatabaseCommandForm> for ScheduleExecutionDatabaseCommand {
    fn from(form: ScheduleExecutionDatabaseCommandForm) -> Self {
        match form {
            ScheduleExecutionDatabaseCommandForm::Vec {
                search_start,
                search_end,
            } => Self::Vec {
                search_start_unix_ms: search_start,
                search_end_unix_ms: search_end,
            },
            ScheduleExecutionDatabaseCommandForm::ByExecutionId {
                schedule_execution_id,
            } => Self::ByExecutionId {
                schedule_execution_id,
            },
            ScheduleExecutionDatabaseCommandForm::ByScheduleId {
                schedule_id,
                schedule_version,
            } => Self::ByScheduleId {
                schedule_id,
                schedule_version,
            },
        }
    }
}
