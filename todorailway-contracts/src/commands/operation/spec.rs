use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OperationCommandCandidate {
    InitDispatchSessionLatest,
    KillSession,
}
