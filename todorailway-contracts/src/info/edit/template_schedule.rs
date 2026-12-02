use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum DraftTemplateScheduleWarning {
    EmptySchedule,
    DeletedTrainPath { index: usize, id: Uuid },
    InvalidScheduleDuration,
    InvalidSpaceTime { id_key: Uuid },
}
