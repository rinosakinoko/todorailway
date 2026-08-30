use crate::{SecDelta, SerializableUtc};
pub use schedule::{
    ScheduleEditCommand, TaskEditCommand, TimelineElementEditCommand, TrainPathEditCommand,
};
use serde::{Deserialize, Serialize};
pub use template_schedule::TemplateScheduleEditCommand;
pub use template_train_path::{TemplateTimelineElementEditCommand, TemplateTrainPathEditCommand};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum EditCommand {
    Schedule(ScheduleEditCommand),
    TemplateSchedule(TemplateScheduleEditCommand),
    TemplateTrainPath(TemplateTrainPathEditCommand),
    Finalize,
    Close,
}
impl EditCommand {
    pub fn kind_str(&self) -> &'static str {
        type C = EditCommand;
        match self {
            C::Schedule(_) => "schedule",
            C::TemplateSchedule(_) => "templateSchedule",
            C::TemplateTrainPath(_) => "templateTrainPath",
            C::Finalize => "finalize",
            C::Close => "close",
        }
    }
}

mod schedule {

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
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
            start_time: SerializableUtc,
        },
        PushTrainPath {
            name: Option<String>,
            train_type: Option<TrainType>,
        },
        InsertTrainPath {
            index: usize,
            name: Option<String>,
            train_type: Option<TrainType>,
        },
        PushTrainPathFromTemplate {
            template_path_id: Uuid,
        },
        InsertTrainPathFromTemplate {
            template_path_id: Uuid,
            index: usize,
        },
        PushSpaceTime {
            duration_sec: SecDelta,
        },
        InsertSpaceTime {
            duration_sec: SecDelta,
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
        PushTask {
            title: Option<String>,
            element_id: Option<Uuid>,
        },
        InsertTask {
            index: usize,
            title: Option<String>,
            element_id: Option<Uuid>,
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
    impl ScheduleEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = ScheduleEditCommand;
            match self {
                C::SetName { .. } => "setName",
                C::SetNote { .. } => "setNote",
                C::DeleteNote => "deleteNote",
                C::SetStartTime { .. } => "setStartTime",
                C::PushTrainPath { .. } => "pushTrainPath",
                C::InsertTrainPath { .. } => "insertTrainPath",
                C::PushTrainPathFromTemplate { .. } => "pushTrainPathFromTemplate",
                C::InsertTrainPathFromTemplate { .. } => "insertTrainPathFromTemplate",
                C::PushSpaceTime { .. } => "pushSpaceTime",
                C::InsertSpaceTime { .. } => "insertSpaceTime",
                C::ReorderTrainPath { .. } => "reorderTrainPath",
                C::RemoveFromTrainPaths { .. } => "removeFromTrainPaths",
                C::EditTrainPath { .. } => "editTrainPath",
                C::PushTask { .. } => "pushTask",
                C::InsertTask { .. } => "insertTask",
                C::ReorderTask { .. } => "reorderTask",
                C::RemoveTask { .. } => "removeTask",
                C::EditTask { .. } => "editTask",
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    pub enum TrainPathEditCommand {
        SetName {
            name: String,
        },
        SetTrainType {
            train_type: TrainType,
        },
        PushTimelineElement,
        InsertTimelineElement {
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
        SetSpaceTime {
            duration_sec: SecDelta,
        },
    }
    impl TrainPathEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = TrainPathEditCommand;
            match self {
                C::SetName { .. } => "setName",
                C::SetTrainType { .. } => "setTrainType",
                C::PushTimelineElement { .. } => "pushTimelineElement",
                C::InsertTimelineElement { .. } => "insertTimelineElement",
                C::RemoveTimelineElement { .. } => "removeTimelineElement",
                C::ReorderTimelineElement { .. } => "reorderTimelineElement",
                C::EditTimelineElement { .. } => "editTimelineElement",
                C::SetSpaceTime { .. } => "setSpaceTime",
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    pub enum TimelineElementEditCommand {
        SetName { name: String },
        SetNote { note: String },
        DeleteNote,
        SegmentDuration { duration_sec: SecDelta },
        BufferDuration { duration_sec: SecDelta },
    }
    impl TimelineElementEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = TimelineElementEditCommand;
            match self {
                C::SetName { .. } => "setName",
                C::SetNote { .. } => "setNote",
                C::DeleteNote => "deleteNote",
                C::SegmentDuration { .. } => "segmentDuration",
                C::BufferDuration { .. } => "bufferDuration",
            }
        }
    }
    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    pub enum TaskEditCommand {
        SetTitle { title: String },
        SetNote { note: String },
        DeleteNote,
        SetElement { element_id: Uuid },
        DeleteElement,
    }
    impl TaskEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = TaskEditCommand;
            match self {
                C::SetTitle { .. } => "setTitle",
                C::SetNote { .. } => "setNote",
                C::DeleteNote => "deleteNote",
                C::SetElement { .. } => "setElement",
                C::DeleteElement => "deleteElement",
            }
        }
    }
}
mod template_schedule {
    use chrono::NaiveTime;

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    pub enum TemplateScheduleEditCommand {
        SetName {
            name: String,
        },
        SetNote {
            note: String,
        },
        DeleteNote,
        SetStartTime {
            start_time: NaiveTime,
        },
        PushTrainPath {
            template_path_id: Uuid,
        },
        InsertTrainPath {
            template_path_id: Uuid,
            index: usize,
        },
        PushSpaceTime {
            duration_sec: SecDelta,
        },
        InsertSpaceTime {
            duration_sec: SecDelta,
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
    impl TemplateScheduleEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = TemplateScheduleEditCommand;
            match self {
                C::SetName { .. } => "setName",
                C::SetNote { .. } => "setNote",
                C::DeleteNote => "deleteNote",
                C::SetStartTime { .. } => "setStartTime",
                C::PushTrainPath { .. } => "pushTrainPath",
                C::InsertTrainPath { .. } => "insertTrainPath",
                C::PushSpaceTime { .. } => "pushSpaceTime",
                C::InsertSpaceTime { .. } => "insertSpaceTime",
                C::ReorderTrainPath { .. } => "reorderTrainPath",
                C::RemoveFromTrainPaths { .. } => "removeFromTrainPaths",
            }
        }
    }
}

mod template_train_path {
    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    pub enum TemplateTrainPathEditCommand {
        SetName {
            name: String,
        },
        SetTrainType {
            train_type: TrainType,
        },
        PushTimelineElement,
        InsertTimelineElement {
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
            command: TemplateTimelineElementEditCommand,
        },
    }
    impl TemplateTrainPathEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = TemplateTrainPathEditCommand;
            match self {
                C::SetName { .. } => "setName",
                C::SetTrainType { .. } => "setTrainType",
                C::PushTimelineElement { .. } => "pushTimelineElement",
                C::InsertTimelineElement { .. } => "insertTimelineElement",
                C::RemoveTimelineElement { .. } => "removeTimelineElement",
                C::ReorderTimelineElement { .. } => "reorderTimelineElement",
                C::EditTimelineElement { .. } => "editTimelineElement",
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[serde(rename_all = "camelCase")]
    pub enum TemplateTimelineElementEditCommand {
        SetName { name: String },
        SetNote { note: String },
        DeleteNote,
        SegmentDuration { duration_sec: SecDelta },
        BufferDuration { duration_sec: SecDelta },
    }
    impl TemplateTimelineElementEditCommand {
        pub fn kind_str(&self) -> &'static str {
            type C = TemplateTimelineElementEditCommand;
            match self {
                C::SetName { .. } => "setName",
                C::SetNote { .. } => "setNote",
                C::DeleteNote => "deleteNote",
                C::SegmentDuration { .. } => "segmentDuration",
                C::BufferDuration { .. } => "bufferDuration",
            }
        }
    }
}
