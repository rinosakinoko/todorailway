use chrono::{DateTime, TimeDelta, Utc};
pub use schedule::{
    ScheduleEditCommand, TaskEditCommand, TimelineElementEditCommand, TrainPathEditCommand,
};
use serde::{Deserialize, Serialize};
pub use template_schedule::TemplateScheduleEditCommand;
pub use template_train_path::{TemplateTimelineElementEditCommand, TemplateTrainPathEditCommand};
use todorailway_types::TimelineElementId;
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum EditCommand {
    Schedule(ScheduleEditCommand),
    TemplateSchedule(TemplateScheduleEditCommand),
    TemplateTrainPath(TemplateTrainPathEditCommand),
    Finalize,
    TemporarilyClose,
}

mod schedule {

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum ScheduleEditCommand {
        SetName {
            name: String,
        },
        SetNote {
            note: String,
        },
        DeleteNote,
        SetStartTime {
            start_time: DateTime<Utc>,
        },
        PushTrainPath,
        InsertTrainPath {
            index: usize,
        },
        PushTrainPathFromTemplate {
            template_id: Uuid,
        },
        InsertTrainPathFromTemplate {
            template_id: Uuid,
            index: usize,
        },
        PushSpaceTime {
            duration: TimeDelta,
        },
        InsertSpaceTime {
            duration: TimeDelta,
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
            command: TrainPathEditCommand,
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
            command: TaskEditCommand,
        },
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum TrainPathEditCommand {
        SetName {
            name: String,
        },
        SetTrainType {
            train_type: TrainType,
        },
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
            command: TimelineElementEditCommand,
        },
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum TimelineElementEditCommand {
        Name { name: String },
        Note { note: String },
        DeleteNote,
        SegmentDuration { duration: TimeDelta },
        BufferDuration { duration: TimeDelta },
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum TaskEditCommand {
        SetTitle { title: String },
        SetNote { note: String },
        DeleteNote,
        SetSegment { segment_id: Uuid },
        DeleteSegment,
    }
}
mod template_schedule {
    use chrono::NaiveTime;

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum TemplateScheduleEditCommand {
        SetName {
            name: String,
        },
        SetNote {
            note: String,
        },
        DeleteNote,
        SetStartTime(NaiveTime),
        PushTrainPath(TemplateTrainPathRestoreMap),
        InsertTrainPath {
            path: TemplateTrainPathRestoreMap,
            index: usize,
        },
        PushSpaceTime(TimeDelta),
        InsertSpaceTime {
            duration: TimeDelta,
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
}

mod template_train_path {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum TemplateTrainPathEditCommand {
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

    #[derive(Debug, Serialize, Deserialize, Clone, TS)]
    #[serde(rename_all = "camelCase")]
    pub enum TemplateTimelineElementEditCommand {
        Name(String),
        Note(String),
        DeleteNote,
        SegmentDuration(Duration),
        BufferDuration(Duration),
    }
}
