use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub struct CurrentDispatcherInfo {
    pub status: TrainStatus,
    pub available_actions: Vec<Action>,
}

/// ユーザーの入力をそのまま送るためのDTO
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum Action {
    // -----------------
    // Dispatcher
    // -----------------
    InitFromJson { json: String },
    InitFromNow { now: DateTime<Utc> },
    Kill,
    StartDirect { now: DateTime<Utc> },

    // -----------------
    // 運行中
    // -----------------
    Start { now: DateTime<Utc> },
    End { now: DateTime<Utc> },
    Delay { now: DateTime<Utc> },

    // -----------------
    // 再計画関連
    // -----------------
    RequestReplan { now: DateTime<Utc> },
    ApplyReplan { now: DateTime<Utc> },
    DeclineReplan { now: DateTime<Utc> },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TrainStatus {
    Idle,
    Pending {
        train_path_id: uuid::Uuid,
    },
    Running {
        train_path_id: uuid::Uuid,
        timeline_element_id: uuid::Uuid,
        element_start: DateTime<Utc>,
    },
}
#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    CurrentDispatcherInfo::export_all(&conf).expect("TS bindings export failed");
}
