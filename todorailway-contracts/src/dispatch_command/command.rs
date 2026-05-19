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

    #[serde(rename_all = "camelCase")]
    Terminate {
        now: DateTime<Utc>,
    },

    TemporarilyClose,
}
