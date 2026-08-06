use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::{ApiError, DispatchSessionInfo, EditSessionInfo, OperationCommandCandidate};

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
    Dispatch { details: DispatchSessionInfo },
    Edit { details: EditSessionInfo },
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum DatabaseInitStatus {
    Initializing,
    Ready,
    Failed { error: ApiError },
}

#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn export_bindings() {
        let conf = ts_rs::Config::new();
        OperationInfo::export_all(&conf).expect("TS bindings export failed");
    }
}
