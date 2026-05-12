use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum TrainDispatchCommand {
    Start { now: DateTime<Utc> },
    Next { now: DateTime<Utc> },
}
