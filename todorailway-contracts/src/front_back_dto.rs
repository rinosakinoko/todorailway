use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::TrainType;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct CurrentDispatcherInfo {
    pub schedule_id: Uuid,
    pub schedule_name: String,
    pub status: TrainStatus,
    pub available_actions: Vec<Action>,
}

/// ユーザーの入力をそのまま送るためのDTO
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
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
    CompleteTask { task_id: Uuid, now: DateTime<Utc> },
    Delay { now: DateTime<Utc> },

    // -----------------
    // 再計画関連
    // -----------------
    RequestReplan { now: DateTime<Utc> },
    ApplyReplan { now: DateTime<Utc> },
    DeclineReplan { now: DateTime<Utc> },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub enum TrainStatus {
    Idle,
    Pending {
        path_info: TrainPathInfo,
    },
    Running {
        path_info: TrainPathInfo,
        element_info: TimelineElementInfo,
        tasks: Vec<TaskInfo>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathInfo {
    id: Uuid,
    name: String,
    train_type: TrainType,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct TimelineElementInfo {
    id: uuid::Uuid,
    name: String,
    element_start: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct TaskInfo {
    id: Uuid,
    title: String,
}
#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    CurrentDispatcherInfo::export_all(&conf).expect("TS bindings export failed");
}
