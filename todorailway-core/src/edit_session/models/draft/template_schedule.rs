mod for_edit;
mod persist_map;
mod restore_map;
mod view;

pub(crate) use for_edit::{DraftTemplateSchedule, TemplateTrainPathOrSpaceTimeForDraft};

pub use persist_map::{
    DraftTemplateSchedulePersistMap, TemplateTrainPathOrSpaceTimeForDraftPersistMap,
};
pub use restore_map::{
    DraftTemplateScheduleRestoreMap, TemplateTrainPathOrSpaceTimeForDraftRestoreMap,
};
pub use view::{
    DraftTemplateScheduleView, TemplateTimelineElementViewForDraft,
    TemplateTrainPathOrSpaceTimeForDraftView, TemplateTrainPathViewForDraft,
};
