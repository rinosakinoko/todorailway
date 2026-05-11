use serde::Serialize;
use thiserror::Error;

use crate::models::id::ScheduleKey;

#[derive(Debug, Serialize, Error)]
#[serde(tag = "code", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PersistenceError {
    #[error("The builder received a schedule key that does not match the expected schedule key. Expected: `{:#?}`, Received: `{:#?}`", expected, received)]
    BuilderReceivedInvalidScheduleKey {
        expected: ScheduleKey,
        received: ScheduleKey,
    },
}
