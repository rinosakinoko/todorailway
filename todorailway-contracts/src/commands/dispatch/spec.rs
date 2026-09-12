use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::TaskView;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DispatchCommandCandidate {
    TemporarilyClose,
    // 運行中
    Start,
    Next,
    Terminate,
    #[serde(rename_all = "camelCase")]
    CompleteTask {
        tasks: Vec<TaskView>,
    },
}
