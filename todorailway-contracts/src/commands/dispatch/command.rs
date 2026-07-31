use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum DispatchCommand {
    Start { now: DateTime<Utc> },
    Next { now: DateTime<Utc> },
    CompleteTask { task_id: Uuid, now: DateTime<Utc> },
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
