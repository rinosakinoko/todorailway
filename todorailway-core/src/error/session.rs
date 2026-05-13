use serde::Serialize;
use thiserror::Error;

use crate::models::id::ScheduleKey;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SessionError {
    #[error("Schedule key inconsistency detected. Dispatcher schedule key: `{}`, Schedule schedule key: `{}`, Actual data schedule key: `{}`", dispatcher_schedule_key, schedule_schedule_key, actual_schedule_key)]
    InconsistentScheduleKey {
        dispatcher_schedule_key: ScheduleKey,
        schedule_schedule_key: ScheduleKey,
        actual_schedule_key: ScheduleKey,
    },

    #[error("Snapshot and actual data inconsistency detected. {details}")]
    InconsistentSnapshotAndActual { details: String },
}
