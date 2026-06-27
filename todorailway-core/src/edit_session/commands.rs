use chrono::Duration;
use todorailway_types::TrainType;

use crate::edit_session::models::DraftTemplateTrainPathMapping;

pub enum EditSessionInitOption {
    NewTemplateTrainPath,
    NewTemplateSchedule,
    NewSchedule,
    RestoreTemplateTrainPath(DraftTemplateTrainPathMapping),
}
pub enum EditCommandForTemplateTrainPath {
    SetName(String),
    SetTrainType(TrainType),
    PushNewTimelineElement,
    InsertNewTimelineElement {
        index: usize,
    },
    RemoveTimelineElement {
        index: usize,
    },
    ReorderTimelineElement {
        from_index: usize,
        to_index: usize,
    },
    EditTimelineElement {
        index: usize,
        setting: TimelineElementSetting,
    },
}

pub enum TimelineElementSetting {
    SegmentName(String),
    SegmentNote(Option<String>),
    SegmentDuration(Duration),
    BufferName(String),
    BufferDuration(Duration),
}
