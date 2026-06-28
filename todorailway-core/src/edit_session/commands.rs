use chrono::{Duration, NaiveTime};
use todorailway_types::TrainType;

use crate::{
    edit_session::{models::DraftTemplateTrainPathMapping, DraftTemplateScheduleMapping},
    models::ValidatedTemplateTrainPath,
};

pub enum EditSessionInitOption {
    NewTemplateTrainPath,
    NewTemplateSchedule,
    RestoreTemplateSchedule {
        schedule_mapping: DraftTemplateScheduleMapping,
        validated_train_paths: Vec<ValidatedTemplateTrainPath>,
    },
    NewSchedule,
    RestoreTemplateTrainPath(DraftTemplateTrainPathMapping),
}

pub enum EditCommandForTemplateSchedule {
    SetName(String),
    SetNote(Option<String>),
    SetStartTime(NaiveTime),
    PushTrainPath(ValidatedTemplateTrainPath),
    InsertTrainPath {
        path: ValidatedTemplateTrainPath,
        index: usize,
    },
    PushSpaceTime(Duration),
    InsertSpaceTime {
        duration: Duration,
        index: usize,
    },
    ReorderTrainPath {
        from_index: usize,
        to_index: usize,
    },
    RemoveFromTrainPaths {
        index: usize,
    },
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
