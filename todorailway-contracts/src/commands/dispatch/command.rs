use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::SerializableUtc;
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DispatchCommand {
    Progress { now: SerializableUtc },
    CompleteTask { task_id: Uuid, now: SerializableUtc },
    Terminate,
    TemporarilyClose,
}

impl DispatchCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::Progress { .. } => "progress",
            Self::CompleteTask { .. } => "completeTask",
            Self::Terminate => "terminate",
            Self::TemporarilyClose => "temporarilyClose",
        }
    }
}
