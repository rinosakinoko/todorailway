use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::SerializableUtc;
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DispatchCommand {
    Start { now: SerializableUtc },
    Next { now: SerializableUtc },
    CompleteTask { task_id: Uuid, now: SerializableUtc },
    Terminate,
    TemporarilyClose,
}

impl DispatchCommand {
    pub fn kind_str(&self) -> &'static str {
        match self {
            DispatchCommand::Start { .. } => "start",
            DispatchCommand::Next { .. } => "next",
            DispatchCommand::CompleteTask { .. } => "completeTask",
            DispatchCommand::Terminate => "terminate",
            DispatchCommand::TemporarilyClose => "temporarilyClose",
        }
    }
}
