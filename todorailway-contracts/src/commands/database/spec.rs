use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DatabaseCommandCandidate {
    FetchScheduleList,
    FetchTemplateScheduleList,
    DeleteTemplateSchedule,
    FetchTemplateTrainPathList,
    DeleteTemplateTrainPath,

    FetchDraftScheduleList,
    DeleteDraftSchedule,
    FetchDraftTemplateScheduleList,
    DeleteDraftTemplateSchedule,
    FetchDraftTemplateTrainPathList,
    DeleteDraftTemplateTrainPath,

    FetchScheduleExecutionList,
    FetchScheduleExecutionByExecutionId,
    FetchScheduleExecutionByScheduleId,
}
