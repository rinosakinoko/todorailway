use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
pub enum OperationCommand {
    KillSession,
    InitDispatchSessionLatest { now: DateTime<Utc> },
}
