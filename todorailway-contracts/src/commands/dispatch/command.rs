use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
pub enum DispatchCommand {
    // 運行系
    #[serde(rename_all = "camelCase")]
    Start {
        now: DateTime<Utc>,
    },

    #[serde(rename_all = "camelCase")]
    Next {
        now: DateTime<Utc>,
    },

    #[serde(rename_all = "camelCase")]
    CompleteTask {
        task_id: Uuid,
        now: DateTime<Utc>,
    },

    Terminate,
    TemporarilyClose,
}

impl DispatchCommand {
    pub fn kind(&self) -> &'static str {
        match self {
            DispatchCommand::Start { .. } => "start",
            DispatchCommand::Next { .. } => "next",
            DispatchCommand::CompleteTask { .. } => "completeTask",
            DispatchCommand::Terminate => "terminate",
            DispatchCommand::TemporarilyClose => "temporarilyClose",
        }
    }
}
