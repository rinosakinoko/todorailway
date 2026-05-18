use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::DispatchCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DispatchCommandForm {
    // Dispatcher
    #[serde(rename_all = "camelCase")]
    InitFromNow {
        now: DateTime<Utc>,
    },
    TemporarilyClose,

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
    Terminate {
        now: DateTime<Utc>,
    },
    #[serde(rename_all = "camelCase")]
    CompleteTask {
        task_id: Uuid,
        now: DateTime<Utc>,
    },
}

impl From<DispatchCommandForm> for DispatchCommand {
    fn from(form: DispatchCommandForm) -> Self {
        match form {
            DispatchCommandForm::InitFromNow { now } => Self::InitFromNow { now },
            DispatchCommandForm::TemporarilyClose => Self::TemporarilyClose,
            DispatchCommandForm::Start { now } => Self::Start { now },
            DispatchCommandForm::Next { now } => Self::Next { now },
            DispatchCommandForm::Terminate { now } => Self::Terminate { now },
            DispatchCommandForm::CompleteTask { task_id, now } => {
                Self::CompleteTask { task_id, now }
            }
        }
    }
}
