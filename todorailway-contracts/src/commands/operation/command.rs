use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
pub enum OperationCommand {
    InitDispatchSessionLatest { now: DateTime<Utc> },
}

impl OperationCommand {
    pub fn kind(&self) -> &'static str {
        match self {
            OperationCommand::InitDispatchSessionLatest { .. } => "initDispatchSessionLatest",
        }
    }
}
