use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub info: DispatcherInfo,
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
    InitFromJson,
    InitFromNow,
    Kill,

    // -----------------
    // 運行中
    // -----------------
    Start,
    End,
    CompleteTask,
    Delay,

    // -----------------
    // 再計画関連
    // -----------------
    RequestReplan,
    ApplyReplan,
    DeclineReplan,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DispatcherInfo {
    Idle {
        schedule: SchedueleInfo,
    },
    Pending {
        schedule: SchedueleInfo,
        train_path: TrainPathInfo,
    },
    Running {
        schedule: SchedueleInfo,
        train_path: TrainPathInfo,
        timeline_element: TimelineElementInfo,
        tasks: Vec<TaskInfo>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct SchedueleInfo {
    pub id: Uuid,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct TrainPathInfo {
    pub id: Uuid,
    pub name: String,
    pub train_type: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TimelineElementInfo {
    Segment {
        id: Uuid,
        name: String,
        start: DateTime<Utc>,
    },
    Buffer {
        id: Uuid,
        name: Option<String>,
        start: DateTime<Utc>,
    },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/currentDispatcherInfo.ts")]
#[serde(rename_all = "camelCase")]
pub struct TaskInfo {
    pub id: Uuid,
    pub title: String,
    pub note: Option<String>,
}

#[test]
fn export_bindings() {
    let conf = ts_rs::Config::new();
    AppInfo::export_all(&conf).expect("TS bindings export failed");
}
