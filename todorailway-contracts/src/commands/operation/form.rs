use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::OperationCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum OperationCommandForm {
    InitDispatchSessionLatest { now: DateTime<Utc> },
    KillSession,
}

impl From<OperationCommandForm> for OperationCommand {
    fn from(form: OperationCommandForm) -> Self {
        match form {
            OperationCommandForm::InitDispatchSessionLatest { now } => {
                Self::InitDispatchSessionLatest { now }
            }
            OperationCommandForm::KillSession => Self::KillSession,
        }
    }
}
