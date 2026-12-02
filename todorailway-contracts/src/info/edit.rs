mod schedule;
mod template_schedule;
mod template_train_path;
pub use schedule::{
    DraftScheduleWarning, DraftTaskWarning, DraftTimelineElementWarning, DraftTrainPathWarning,
};
use serde::{Deserialize, Serialize};
pub use template_schedule::DraftTemplateScheduleWarning;
pub use template_train_path::{DraftTemplateTimelineElementWarning, DraftTemplateTrainPathWarning};
use ts_rs::TS;

use crate::{
    DraftScheduleView, DraftTemplateScheduleView, DraftTemplateTrainPathView, EditCommandCandidate,
};

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(rename_all = "camelCase", tag = "editTarget")]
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
