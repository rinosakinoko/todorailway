use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::DispatchCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DispatchCommandForm {
    TemporarilyClose {},
    Start { now: DateTime<Utc> },
    Next { now: DateTime<Utc> },
    Terminate {},
    CompleteTask { task_id: Uuid, now: DateTime<Utc> },
}

impl DispatchCommandForm {
    pub fn kind_str(&self) -> &'static str {
        match self {
            DispatchCommandForm::TemporarilyClose { .. } => "temporarilyClose",
            DispatchCommandForm::Start { .. } => "start",
            DispatchCommandForm::Next { .. } => "next",
            DispatchCommandForm::Terminate { .. } => "terminate",
            DispatchCommandForm::CompleteTask { .. } => "completeTask",
        }
    }
}

impl From<DispatchCommandForm> for DispatchCommand {
    fn from(form: DispatchCommandForm) -> Self {
        match form {
            DispatchCommandForm::TemporarilyClose { .. } => Self::TemporarilyClose,
            DispatchCommandForm::Start { now } => Self::Start { now },
            DispatchCommandForm::Next { now } => Self::Next { now },
            DispatchCommandForm::Terminate { .. } => Self::Terminate,
            DispatchCommandForm::CompleteTask { task_id, now } => {
                Self::CompleteTask { task_id, now }
            }
        }
    }
}
