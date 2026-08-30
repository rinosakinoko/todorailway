use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};
use todorailway_types::TrainType;

use crate::{
    edit_session::{
        models::DraftTemplateTrainPathMapping, DraftScheduleMapping,
        DraftTemplateScheduleRestoreMap, TemplateScheduleRestoreMap, TemplateTrainPathRestoreMap,
    },
    models::ScheduleMapping,
};

pub use domain::{
    EditCommandForSchedule, EditCommandForTask, EditCommandForTimelineElement,
    EditCommandForTrainPath,
};
pub use template::{
    EditCommandForTemplateSchedule, EditCommandForTemplateTimelineElement,
    EditCommandForTemplateTrainPath,
};

pub enum EditSessionInitOption {
    NewTemplateSchedule {
        name: String,
        start_time: NaiveTime,
    },
    RestoreTemplateSchedule(DraftTemplateScheduleRestoreMap),
    // ReEditTemplateSchedule(TemplateScheduleRestoreMap),
    NewTemplateTrainPath {
        name: String,
        train_type: TrainType,
    },
    RestoreTemplateTrainPath(DraftTemplateTrainPathMapping),
    // ReEditTemplateTrainPath(TemplateTrainPathRestoreMap),
    NewSchedule {
        name: String,
        start_time: DateTime<Utc>,
    },
    NewScheduleFromTemplate(TemplateScheduleRestoreMap, NaiveDate),
    RestoreSchedule(DraftScheduleMapping),
    ReEditSchedule(ScheduleMapping),
}

mod domain {
    use chrono::{DateTime, Utc};
    use todorailway_types::TimelineElementId;

    use super::*;

    pub enum EditCommandForSchedule {
        SetName(String),
        SetNote(String),
        DeleteNote,
        SetStartTime(DateTime<Utc>),
        PushTrainPath {
            name: String,
            train_type: TrainType,
        },
        InsertTrainPath {
            index: usize,
            name: String,
            train_type: TrainType,
        },
        PushTrainPathFromTemplate(TemplateTrainPathRestoreMap),
        InsertTrainPathFromTemplate {
            template: TemplateTrainPathRestoreMap,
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
        EditTrainPath {
            index: usize,
            command: EditCommandForTrainPath,
        },
        PushTask {
            title: String,
            element_id: Option<TimelineElementId>,
        },
        InsertTask {
            index: usize,
            title: String,
            element_id: Option<TimelineElementId>,
        },
        ReorderTask {
            from_index: usize,
            to_index: usize,
        },
        RemoveTask {
            index: usize,
        },
        EditTask {
            index: usize,
            command: EditCommandForTask,
        },
    }
    pub enum EditCommandForTrainPath {
        SetName(String),
        SetTrainType(TrainType),
        PushTimelineElement {
            name: String,
            segment: Duration,
            buffer: Duration,
        },
        InsertTimelineElement {
            index: usize,
            name: String,
            segment: Duration,
            buffer: Duration,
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
            command: EditCommandForTimelineElement,
        },
        SetSpaceTime {
            duration: Duration,
        },
    }
    pub enum EditCommandForTimelineElement {
        SetName(String),
        SetNote(String),
        DeleteNote,
        SegmentDuration(Duration),
        BufferDuration(Duration),
    }
    pub enum EditCommandForTask {
        SetTitle(String),
        SetNote(String),
        DeleteNote,
        SetElement(TimelineElementId),
        DeleteElement,
    }
}
mod template {
    use super::*;
    pub enum EditCommandForTemplateSchedule {
        SetName(String),
        SetNote(String),
        DeleteNote,
        SetStartTime(NaiveTime),
        PushTrainPath(TemplateTrainPathRestoreMap),
        InsertTrainPath {
            path: TemplateTrainPathRestoreMap,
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
        PushTimelineElement {
            name: String,
            segment: Duration,
            buffer: Duration,
        },
        InsertTimelineElement {
            index: usize,
            name: String,
            segment: Duration,
            buffer: Duration,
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
            command: EditCommandForTemplateTimelineElement,
        },
    }

    pub enum EditCommandForTemplateTimelineElement {
        SetName(String),
        SetNote(String),
        DeleteNote,
        SegmentDuration(Duration),
        BufferDuration(Duration),
    }
}
