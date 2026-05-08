use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActionCommand {
    // Dispatcher
    #[serde(rename_all = "camelCase")]
    InitFromNow {
        now: DateTime<Utc>,
    },
    Kill,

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
    #[serde(rename_all = "camelCase")]
    Delay {
        delay_minutes: u32,
        now: DateTime<Utc>,
    },

    // 再計画関連
    #[serde(rename_all = "camelCase")]
    RequestReplan {
        reason: String,
        now: DateTime<Utc>,
    },

    #[serde(rename_all = "camelCase")]
    ApplyReplan {
        now: DateTime<Utc>,
    },

    #[serde(rename_all = "camelCase")]
    DeclineReplan {
        reason: String,
        now: DateTime<Utc>,
    },
}
