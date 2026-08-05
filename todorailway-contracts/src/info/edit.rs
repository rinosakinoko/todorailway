mod schedule;
mod template_schedule;
mod template_train_path;
pub use schedule::{
    DraftScheduleView, DraftScheduleWarning, DraftTaskView, DraftTaskWarning,
    DraftTimelineElementView, DraftTimelineElementWarning, DraftTrainPathOrSpaceTimeView,
    DraftTrainPathView, DraftTrainPathWarning,
};
use serde::{Deserialize, Serialize};
pub use template_schedule::{
    DraftTemplateScheduleView, DraftTemplateScheduleWarning, TemplateTimelineElementViewForDraft,
    TemplateTrainPathOrSpaceTimeForDraftView, TemplateTrainPathViewForDraft,
};
pub use template_train_path::{
    DraftTemplateTimelineElementView, DraftTemplateTimelineElementWarning,
    DraftTemplateTrainPathView, DraftTemplateTrainPathWarning,
};
use ts_rs::TS;

use crate::EditCommandCandidate;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "edit_target")]
pub enum EditSessionInfo {
    Schedule {
        view: DraftScheduleView,
        warnings: Vec<DraftScheduleWarning>,
        available_commands: Vec<EditCommandCandidate>,
    },
    TemplateSchedule {
        view: DraftTemplateScheduleView,
        warnings: Vec<DraftTemplateScheduleWarning>,
        available_commands: Vec<EditCommandCandidate>,
    },
    TemplateTrainPath {
        view: DraftTemplateTrainPathView,
        warnings: Vec<DraftTemplateTrainPathWarning>,
        available_commands: Vec<EditCommandCandidate>,
    },
}
