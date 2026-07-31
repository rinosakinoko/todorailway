mod schedule_view;
mod template_schedule_view;
mod template_train_path_view;
pub use schedule_view::{
    DraftScheduleView, DraftTaskView, DraftTimelineElementView, DraftTrainPathOrSpaceTimeView,
    DraftTrainPathView,
};
use serde::{Deserialize, Serialize};
pub use template_schedule_view::{
    DraftTemplateScheduleView, TemplateTrainPathOrSpaceTimeForDraftView,
};
pub use template_train_path_view::{DraftTemplateTimelineElementView, DraftTemplateTrainPathView};
use ts_rs::TS;

use crate::EditCommandCandidate;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase")]
pub struct EditSessionInfo {
    pub view: EditSessionView,
    pub available_commands: Vec<EditCommandCandidate>,
}

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EditSessionView {
    Schedule(DraftScheduleView),
    TemplateSchedule(DraftTemplateScheduleView),
    TemplateTrainPath(DraftTemplateTrainPathView),
}
