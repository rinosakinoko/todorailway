use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::TaskDispatchView;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DispatchCommandCandidate {
    TemporarilyClose,
    // 運行中
    Progress,
    Terminate,
    #[serde(rename_all = "camelCase")]
    CompleteTask {
        tasks: Vec<TaskDispatchView>,
    },
}
