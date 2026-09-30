use std::fmt::Display;

use crate::{
    edit_session::{
        models::DraftTemplateTrainPathMapping, DraftScheduleMapping,
        DraftTemplateScheduleRestoreMap, TemplateScheduleRestoreMap, TemplateTrainPathRestoreMap,
    },
    models::ScheduleMapping,
};
use chrono::{DateTime, Duration, NaiveDate, NaiveTime, Utc};

use todorailway_types::TrainType;
use todorailway_types::{TimelineElementId, TrainPathId};
use uuid::Uuid;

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
    DraftTemplateSchedule(DraftTemplateScheduleRestoreMap),
    // ReEditTemplateSchedule(TemplateScheduleRestoreMap),
    NewTemplateTrainPath {
        name: String,
        train_type: TrainType,
    },
    DraftTemplateTrainPath(DraftTemplateTrainPathMapping),
    ReEditTemplateTrainPath(TemplateTrainPathRestoreMap),
    NewSchedule {
        name: String,
        start_time: DateTime<Utc>,
    },
    NewScheduleFromTemplate(TemplateScheduleRestoreMap, NaiveDate),
    DraftSchedule(DraftScheduleMapping),
    ReEditSchedule(ScheduleMapping),
}
impl EditSessionInitOption {
    pub fn kind_str(&self) -> &'static str {
        match self {
            Self::NewTemplateSchedule { .. } => "NewTemplateSchedule",
            Self::DraftTemplateSchedule(_) => "DraftTemplateSchedule",
            Self::NewTemplateTrainPath { .. } => "NewTemplateTrainPath",
            Self::DraftTemplateTrainPath(_) => "DraftTemplateTrainPath",
            Self::ReEditTemplateTrainPath(_) => "ReEditTemplateTrainPath",
            Self::NewSchedule { .. } => "NewSchedule",
            Self::NewScheduleFromTemplate(_, _) => "NewScheduleFromTemplate",
            Self::DraftSchedule(_) => "DraftSchedule",
            Self::ReEditSchedule(_) => "ReEditSchedule",
        }
    }
}
impl Display for EditSessionInitOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.kind_str())
    }
}

mod domain {

    use todorailway_types::TaskId;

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

        RemoveTrainPath {
            id: TrainPathId,
        },
        RemoveSpaceTime {
            id_key: Uuid,
        },
        EditTrainPath {
            id: TrainPathId,
            command: EditCommandForTrainPath,
        },
        SetSpaceTimeDuration {
            id_key: Uuid,
            duration: Duration,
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
            id: TaskId,
        },
        EditTask {
            id: TaskId,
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
            id: TimelineElementId,
        },
        ReorderTimelineElement {
            from_index: usize,
            to_index: usize,
        },
        EditTimelineElement {
            id: TimelineElementId,
            command: EditCommandForTimelineElement,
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
    use todorailway_types::TemplateTrainPathId;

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
        RemoveTrainPath {
            id: TemplateTrainPathId,
        },
        RemoveSpaceTime {
            id_key: Uuid,
        },
        SetSpaceTimeDuration {
            id_key: Uuid,
            duration: Duration,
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
            id_key: Uuid,
        },
        ReorderTimelineElement {
            from_index: usize,
            to_index: usize,
        },
        EditTimelineElement {
            id_key: Uuid,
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
