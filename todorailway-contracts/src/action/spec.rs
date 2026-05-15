use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::TaskView;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct ActionCommandSpec {
    pub kind: ActionKind,
    pub parameter_candidate: ActionParameterCandidate,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub enum ActionKind {
    // Dispatcher
    InitFromNow,
    Kill,

    // 運行中
    Start,
    Next,
    CompleteTask,
    Delay,
    Terminate,

    // 再計画関連
    RequestReplan,
    ApplyReplan,
    DeclineReplan,
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActionParameterCandidate {
    None,
    #[serde(rename_all = "camelCase")]
    CompleteTask {
        tasks: Vec<TaskView>,
    },
    #[serde(rename_all = "camelCase")]
    Delay {
        delay_minutes_presets: [u32; 3],
    },
}
