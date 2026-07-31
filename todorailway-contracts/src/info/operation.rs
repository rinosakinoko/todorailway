use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{ApiError, DispatchSessionInfo, OperationCommandCandidate};

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct OperationInfo {
    pub session_info: SessionInfo,
    pub available_commands: Vec<OperationCommandCandidate>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum SessionInfo {
    NotInitialized,
    Dispatch(Box<DispatchSessionInfo>),
    Edit,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DatabaseInitStatus {
    Initializing,
    Ready,
    Failed { error: ApiError },
}
