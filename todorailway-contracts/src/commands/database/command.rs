use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::SerializableUtc;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScheduleDatabaseCommand {
    FetchAllAvailable,
    // FetchLiterallyAll
}
impl ScheduleDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::FetchAllAvailable => "fetchAllAvailable",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateScheduleDatabaseCommand {
    FetchAll,
    Delete { template_schedule_id: Uuid },
}

impl TemplateScheduleDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::FetchAll => "fetchAll",
            Self::Delete { .. } => "delete",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathDatabaseCommand {
    FetchAll,
    Delete { template_train_path_id: Uuid },
}

impl TemplateTrainPathDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::FetchAll => "fetchAll",
            Self::Delete { .. } => "delete",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DraftScheduleDatabaseCommand {
    FetchAll,
    Delete { draft_schedule_id: Uuid },
}
impl DraftScheduleDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::FetchAll => "fetchAll",
            Self::Delete { .. } => "delete",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DraftTemplateScheduleDatabaseCommand {
    FetchAll,
    Delete { draft_template_schedule_id: Uuid },
}

impl DraftTemplateScheduleDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::FetchAll => "fetchAll",
            Self::Delete { .. } => "delete",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DraftTemplateTrainPathDatabaseCommand {
    FetchAll,
    Delete { draft_template_train_path_id: Uuid },
}

impl DraftTemplateTrainPathDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::FetchAll => "fetchAll",
            Self::Delete { .. } => "delete",
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ScheduleExecutionDatabaseCommand {
    Vec {
        search_start_unix_ms: SerializableUtc,
        search_end_unix_ms: SerializableUtc,
    },
    ByExecutionId {
        schedule_execution_id: Uuid,
    },
    ByScheduleId {
        schedule_id: Uuid,
        schedule_version: Option<u64>,
    },
}

impl ScheduleExecutionDatabaseCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Vec { .. } => "scheduleExecutionVec",
            Self::ByExecutionId { .. } => "scheduleExecutionByExecutionId",
            Self::ByScheduleId { .. } => "scheduleExecutionByScheduleId",
        }
    }
}
