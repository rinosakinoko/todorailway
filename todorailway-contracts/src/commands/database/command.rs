use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScheduleDatabaseCommand {
    FetchAllAvailable,
    // FetchLiterallyAll
}
impl ScheduleDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            ScheduleDatabaseCommand::FetchAllAvailable => "fetchAllAvailable",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateScheduleDatabaseCommand {
    FetchAll,
    Delete { schedule_id: Uuid },
}

impl TemplateScheduleDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            TemplateScheduleDatabaseCommand::FetchAll => "fetchAll",
            TemplateScheduleDatabaseCommand::Delete { .. } => "delete",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathDatabaseCommand {
    FetchAll,
    Delete { path_id: Uuid },
}

impl TemplateTrainPathDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            TemplateTrainPathDatabaseCommand::FetchAll => "fetchAll",
            TemplateTrainPathDatabaseCommand::Delete { .. } => "delete",
        }
    }
}
