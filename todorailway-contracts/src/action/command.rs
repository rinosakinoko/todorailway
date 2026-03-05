use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActionCommand {
    // Dispatcher
    InitFromJson {
        json: String,
    },
    InitFromNow {
        now: DateTime<Utc>,
    },
    Kill,

    // 運行中
    Start {
        now: DateTime<Utc>,
    },
    End {
        now: DateTime<Utc>,
    },
    CompleteTask {
        task_id: Uuid,
        now: DateTime<Utc>,
    },
    Delay {
        delay_minutes: u32,
        now: DateTime<Utc>,
    },

    // 再計画関連
    RequestReplan {
        reason: String,
        now: DateTime<Utc>,
    },
    ApplyReplan {
        now: DateTime<Utc>,
    },
    DeclineReplan {
        reason: String,
        now: DateTime<Utc>,
    },
}
