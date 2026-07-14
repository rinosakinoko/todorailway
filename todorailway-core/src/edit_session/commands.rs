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
    NewTemplateSchedule,
    RestoreTemplateSchedule(DraftTemplateScheduleRestoreMap),

    NewTemplateTrainPath,
    RestoreTemplateTrainPath(DraftTemplateTrainPathMapping),

    NewSchedule(DateTime<Utc>),
    NewScheduleFromTemplate(TemplateScheduleRestoreMap, NaiveDate),
    RestoreSchedule(DraftScheduleMapping),
    ReEditSchedule(ScheduleMapping),
}

pub enum AvailableCommands {
    Schedule {
        context: ScheduleEditContext,
        train_paths: Vec<TrainPathEditContext>,
        tasks_count: usize,
    },
    TemplateSchedule {
        context: ScheduleEditContext,
    },
    TemplateTrainPath {
        timeline_elements_count: usize,
    },
}
pub struct ScheduleEditContext {
    pub train_paths_count: usize,
    pub space_time_idxs: Vec<usize>,
}

pub struct TrainPathEditContext {
    pub train_path_index: usize,
    pub timeline_elements_count: usize,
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
        PushTrainPath,
        InsertTrainPath {
            index: usize,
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
        PushTask,
        InsertTask {
            index: usize,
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
            command: EditCommandForTimelineElement,
        },
    }
    pub enum EditCommandForTimelineElement {
        Name(String),
        Note(String),
        DeleteNote,
        SegmentDuration(Duration),
        BufferDuration(Duration),
    }
    pub enum EditCommandForTask {
        SetTitle(String),
        SetNote(String),
        DeleteNote,
        SetSegment(TimelineElementId),
        DeleteSegment,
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
            command: EditCommandForTemplateTimelineElement,
        },
    }

    pub enum EditCommandForTemplateTimelineElement {
        Name(String),
        Note(String),
        DeleteNote,
        SegmentDuration(Duration),
        BufferDuration(Duration),
    }
}
