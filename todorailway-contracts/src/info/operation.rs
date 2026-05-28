use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::{DispatchSessionInfo, OperationCommandCandidate};

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct OperationInfo {
    // pub operation_id: Uuid,
    pub session_info: SessionInfo,
    pub available_commands: Vec<OperationCommandCandidate>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum SessionInfo {
    NotInitialized,
    Dispatch(Box<DispatchSessionInfo>),
    Edit,
}
