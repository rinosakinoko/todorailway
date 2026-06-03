use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::OperationCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OperationCommandForm {
    InitDispatchSessionLatest { now: DateTime<Utc> },
}

impl OperationCommandForm {
    pub fn kind(&self) -> &'static str {
        match self {
            OperationCommandForm::InitDispatchSessionLatest { .. } => "initDispatchSessionLatest",
        }
    }
}

impl From<OperationCommandForm> for OperationCommand {
    fn from(form: OperationCommandForm) -> Self {
        match form {
            OperationCommandForm::InitDispatchSessionLatest { now } => {
                Self::InitDispatchSessionLatest { now }
            }
        }
    }
}
