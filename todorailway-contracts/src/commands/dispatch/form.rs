use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::DispatchCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DispatchCommandForm {
    // Dispatcher
    TemporarilyClose {
        trace_id: Uuid,
    },

    // 運行系
    #[serde(rename_all = "camelCase")]
    Start {
        trace_id: Uuid,
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    Next {
        trace_id: Uuid,
        now: DateTime<Utc>,
    },

    Terminate {
        trace_id: Uuid,
    },
    #[serde(rename_all = "camelCase")]
    CompleteTask {
        trace_id: Uuid,
        task_id: Uuid,
        now: DateTime<Utc>,
    },
}

impl From<DispatchCommandForm> for DispatchCommand {
    fn from(form: DispatchCommandForm) -> Self {
        match form {
            DispatchCommandForm::TemporarilyClose { .. } => Self::TemporarilyClose,
            DispatchCommandForm::Start { now, .. } => Self::Start { now },
            DispatchCommandForm::Next { now, .. } => Self::Next { now },
            DispatchCommandForm::Terminate { .. } => Self::Terminate,
            DispatchCommandForm::CompleteTask { task_id, now, .. } => {
                Self::CompleteTask { task_id, now }
            }
        }
    }
}
