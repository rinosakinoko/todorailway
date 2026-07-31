use serde::{Deserialize, Serialize};

use ts_rs::TS;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EditCommandCandidate {
    Schedule,
    TemplateSchedule,
    TemplateTrainPath,
    Finalize,
    TemporarilyClose,
}
