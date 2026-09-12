use crate::{SecDelta, SerializableUtc};
pub use schedule::{
    ScheduleEditCommandForm, TaskEditCommandForm, TimelineElementEditCommandForm,
    TrainPathEditCommandForm,
};
use serde::{Deserialize, Serialize};
pub use template_schedule::TemplateScheduleEditCommandForm;
pub use template_train_path::{
    TemplateTimelineElementEditCommandForm, TemplateTrainPathEditCommandForm,
};
use todorailway_types::TrainType;
use ts_rs::TS;
use uuid::Uuid;

use crate::commands::edit::command::EditCommand;

#[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
#[ts(export, export_to = "../../src/bindings/contracts.ts")]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum EditCommandForm {
    Schedule {
        detail: ScheduleEditCommandForm,
    },
    TemplateSchedule {
        detail: TemplateScheduleEditCommandForm,
    },
    TemplateTrainPath {
        detail: TemplateTrainPathEditCommandForm,
    },
    Finalize,
    Close,
}
impl EditCommandForm {
    pub fn kind_str(&self) -> &'static str {
        type F = EditCommandForm;
        match self {
            F::Schedule { .. } => "schedule",
            F::TemplateSchedule { .. } => "templateSchedule",
            F::TemplateTrainPath { .. } => "templateTrainPath",
            F::Finalize => "finalize",
            F::Close => "close",
        }
    }
}
impl From<EditCommandForm> for EditCommand {
    fn from(form: EditCommandForm) -> Self {
        type F = EditCommandForm;
        match form {
            F::Schedule { detail } => Self::Schedule(detail.into()),
            F::TemplateSchedule { detail } => Self::TemplateSchedule(detail.into()),
            F::TemplateTrainPath { detail } => Self::TemplateTrainPath(detail.into()),
            F::Finalize => Self::Finalize,
            F::Close => Self::Close,
        }
    }
}

mod schedule {

    use crate::commands::edit::command::{
        ScheduleEditCommand, TaskEditCommand, TimelineElementEditCommand, TrainPathEditCommand,
    };

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum ScheduleEditCommandForm {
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
            name: String,
            train_type: TrainType,
        },
        InsertTrainPath {
            index: usize,
            name: String,
            train_type: TrainType,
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
        RemoveTrainPath {
            id: Uuid,
        },
        RemoveSpaceTime {
            id_key: Uuid,
        },
        EditTrainPath {
            id: Uuid,
            command: TrainPathEditCommandForm,
        },
        SetSpaceTimeDuration {
            id_key: Uuid,
            duration_sec: SecDelta,
        },
        PushTask {
            title: String,

            #[ts(optional)]
            element_id: Option<Uuid>,
        },
        InsertTask {
            index: usize,
            title: String,

            #[ts(optional)]
            element_id: Option<Uuid>,
        },
        ReorderTask {
            from_index: usize,
            to_index: usize,
        },
        RemoveTask {
            id: Uuid,
        },
        EditTask {
            id: Uuid,
            command: TaskEditCommandForm,
        },
    }
    impl ScheduleEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = ScheduleEditCommandForm;
            match self {
                F::SetName { .. } => "setName",
                F::SetNote { .. } => "setNote",
                F::DeleteNote => "deleteNote",
                F::SetStartTime { .. } => "setStartTime",
                F::PushTrainPath { .. } => "pushTrainPath",
                F::InsertTrainPath { .. } => "insertTrainPath",
                F::PushTrainPathFromTemplate { .. } => "pushTrainPathFromTemplate",
                F::InsertTrainPathFromTemplate { .. } => "insertTrainPathFromTemplate",
                F::PushSpaceTime { .. } => "pushSpaceTime",
                F::InsertSpaceTime { .. } => "insertSpaceTime",
                F::ReorderTrainPath { .. } => "reorderTrainPath",
                F::RemoveTrainPath { .. } => "removeTrainPath",
                F::RemoveSpaceTime { .. } => "removeSpaceTime",
                F::EditTrainPath { .. } => "editTrainPath",
                F::PushTask { .. } => "pushTask",
                F::InsertTask { .. } => "insertTask",
                F::ReorderTask { .. } => "reorderTask",
                F::RemoveTask { .. } => "removeTask",
                F::EditTask { .. } => "editTask",
                F::SetSpaceTimeDuration { .. } => "setSpaceTimeDuration",
            }
        }
    }
    impl From<ScheduleEditCommandForm> for ScheduleEditCommand {
        fn from(form: ScheduleEditCommandForm) -> Self {
            type F = ScheduleEditCommandForm;
            match form {
                F::SetName { name } => Self::SetName { name },
                F::SetNote { note } => Self::SetNote { note },
                F::DeleteNote => Self::DeleteNote,
                F::SetStartTime { start_time } => Self::SetStartTime { start_time },
                F::PushTrainPath { name, train_type } => Self::PushTrainPath { name, train_type },
                F::InsertTrainPath {
                    index,
                    name,
                    train_type,
                } => Self::InsertTrainPath {
                    index,
                    name,
                    train_type,
                },
                F::PushTrainPathFromTemplate { template_path_id } => {
                    Self::PushTrainPathFromTemplate { template_path_id }
                }
                F::InsertTrainPathFromTemplate {
                    template_path_id,
                    index,
                } => Self::InsertTrainPathFromTemplate {
                    template_path_id,
                    index,
                },
                F::PushSpaceTime {
                    duration_sec: duration,
                } => Self::PushSpaceTime {
                    duration_sec: duration,
                },
                F::InsertSpaceTime {
                    duration_sec: duration,
                    index,
                } => Self::InsertSpaceTime {
                    duration_sec: duration,
                    index,
                },
                F::ReorderTrainPath {
                    from_index,
                    to_index,
                } => Self::ReorderTrainPath {
                    from_index,
                    to_index,
                },
                F::RemoveTrainPath { id } => Self::RemoveTrainPath { id },
                F::RemoveSpaceTime { id_key } => Self::RemoveSpaceTime { id_key },
                F::EditTrainPath { id, command } => Self::EditTrainPath {
                    id,
                    command: command.into(),
                },
                F::SetSpaceTimeDuration {
                    id_key,
                    duration_sec,
                } => Self::SetSpaceTimeDuration {
                    id_key,
                    duration_sec,
                },
                F::PushTask { title, element_id } => Self::PushTask { title, element_id },
                F::InsertTask {
                    index,
                    title,
                    element_id,
                } => Self::InsertTask {
                    index,
                    title,
                    element_id,
                },
                F::ReorderTask {
                    from_index,
                    to_index,
                } => Self::ReorderTask {
                    from_index,
                    to_index,
                },
                F::RemoveTask { id } => Self::RemoveTask { id },
                F::EditTask { id, command } => Self::EditTask {
                    id,
                    command: command.into(),
                },
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum TrainPathEditCommandForm {
        SetName {
            name: String,
        },
        SetTrainType {
            train_type: TrainType,
        },
        PushTimelineElement {
            name: String,
            segment_duration_sec: SecDelta,
            buffer_duration_sec: SecDelta,
        },
        InsertTimelineElement {
            index: usize,
            name: String,
            segment_duration_sec: SecDelta,
            buffer_duration_sec: SecDelta,
        },
        RemoveTimelineElement {
            id: Uuid,
        },
        ReorderTimelineElement {
            from_index: usize,
            to_index: usize,
        },
        EditTimelineElement {
            id: Uuid,
            command: TimelineElementEditCommandForm,
        },
    }
    impl TrainPathEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = TrainPathEditCommandForm;
            match self {
                F::SetName { .. } => "setName",
                F::SetTrainType { .. } => "setTrainType",
                F::PushTimelineElement { .. } => "pushTimelineElement",
                F::InsertTimelineElement { .. } => "insertTimelineElement",
                F::RemoveTimelineElement { .. } => "removeTimelineElement",
                F::ReorderTimelineElement { .. } => "reorderTimelineElement",
                F::EditTimelineElement { .. } => "editTimelineElement",
            }
        }
    }
    impl From<TrainPathEditCommandForm> for TrainPathEditCommand {
        fn from(form: TrainPathEditCommandForm) -> Self {
            type F = TrainPathEditCommandForm;
            match form {
                F::SetName { name } => Self::SetName { name },
                F::SetTrainType { train_type } => Self::SetTrainType { train_type },
                F::PushTimelineElement {
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                } => Self::PushTimelineElement {
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                },
                F::InsertTimelineElement {
                    index,
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                } => Self::InsertTimelineElement {
                    index,
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                },
                F::RemoveTimelineElement { id } => Self::RemoveTimelineElement { id },
                F::ReorderTimelineElement {
                    from_index,
                    to_index,
                } => Self::ReorderTimelineElement {
                    from_index,
                    to_index,
                },
                F::EditTimelineElement { id, command } => Self::EditTimelineElement {
                    id,
                    command: command.into(),
                },
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum TimelineElementEditCommandForm {
        SetName { name: String },
        SetNote { note: String },
        DeleteNote,
        SegmentDuration { duration_sec: SecDelta },
        BufferDuration { duration_sec: SecDelta },
    }
    impl TimelineElementEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = TimelineElementEditCommandForm;
            match self {
                F::SetName { .. } => "setName",
                F::SetNote { .. } => "setNote",
                F::DeleteNote => "deleteNote",
                F::SegmentDuration { .. } => "segmentDuration",
                F::BufferDuration { .. } => "bufferDuration",
            }
        }
    }
    impl From<TimelineElementEditCommandForm> for TimelineElementEditCommand {
        fn from(form: TimelineElementEditCommandForm) -> Self {
            type F = TimelineElementEditCommandForm;
            match form {
                F::SetName { name } => Self::SetName { name },
                F::SetNote { note } => Self::SetNote { note },
                F::DeleteNote => Self::DeleteNote,
                F::SegmentDuration {
                    duration_sec: duration,
                } => Self::SegmentDuration {
                    duration_sec: duration,
                },
                F::BufferDuration {
                    duration_sec: duration,
                } => Self::BufferDuration {
                    duration_sec: duration,
                },
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum TaskEditCommandForm {
        SetTitle { title: String },
        SetNote { note: String },
        DeleteNote,
        SetElement { element_id: Uuid },
        DeleteElement,
    }
    impl TaskEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = TaskEditCommandForm;
            match self {
                F::SetTitle { .. } => "setTitle",
                F::SetNote { .. } => "setNote",
                F::DeleteNote => "deleteNote",
                F::SetElement { .. } => "setElement",
                F::DeleteElement => "deleteElement",
            }
        }
    }
    impl From<TaskEditCommandForm> for TaskEditCommand {
        fn from(form: TaskEditCommandForm) -> Self {
            type F = TaskEditCommandForm;
            match form {
                F::SetTitle { title } => Self::SetTitle { title },
                F::SetNote { note } => Self::SetNote { note },
                F::DeleteNote => Self::DeleteNote,
                F::SetElement { element_id } => Self::SetElement { element_id },
                F::DeleteElement => Self::DeleteElement,
            }
        }
    }
}
mod template_schedule {
    use chrono::NaiveTime;

    use crate::commands::edit::command::TemplateScheduleEditCommand;

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum TemplateScheduleEditCommandForm {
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
        RemoveTrainPath {
            template_path_id: Uuid,
        },
        RemoveSpaceTime {
            id_key: Uuid,
        },
        SetSpaceTimeDuration {
            id_key: Uuid,
            duration_sec: SecDelta,
        },
    }

    impl TemplateScheduleEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = TemplateScheduleEditCommandForm;
            match self {
                F::SetName { .. } => "setName",
                F::SetNote { .. } => "setNote",
                F::DeleteNote => "deleteNote",
                F::SetStartTime { .. } => "setStartTime",
                F::PushTrainPath { .. } => "pushTrainPath",
                F::InsertTrainPath { .. } => "insertTrainPath",
                F::PushSpaceTime { .. } => "pushSpaceTime",
                F::InsertSpaceTime { .. } => "insertSpaceTime",
                F::ReorderTrainPath { .. } => "reorderTrainPath",
                F::RemoveTrainPath { .. } => "removeTrainPath",
                F::RemoveSpaceTime { .. } => "removeSpaceTime",
                F::SetSpaceTimeDuration { .. } => "setSpaceTimeDuration",
            }
        }
    }

    impl From<TemplateScheduleEditCommandForm> for TemplateScheduleEditCommand {
        fn from(form: TemplateScheduleEditCommandForm) -> Self {
            type F = TemplateScheduleEditCommandForm;
            match form {
                F::SetName { name } => Self::SetName { name },
                F::SetNote { note } => Self::SetNote { note },
                F::DeleteNote => Self::DeleteNote,
                F::SetStartTime { start_time } => Self::SetStartTime { start_time },
                F::PushTrainPath { template_path_id } => Self::PushTrainPath { template_path_id },
                F::InsertTrainPath {
                    template_path_id,
                    index,
                } => Self::InsertTrainPath {
                    template_path_id,
                    index,
                },
                F::PushSpaceTime {
                    duration_sec: duration,
                } => Self::PushSpaceTime {
                    duration_sec: duration,
                },
                F::InsertSpaceTime {
                    duration_sec: duration,
                    index,
                } => Self::InsertSpaceTime {
                    duration_sec: duration,
                    index,
                },
                F::ReorderTrainPath {
                    from_index,
                    to_index,
                } => Self::ReorderTrainPath {
                    from_index,
                    to_index,
                },
                F::RemoveTrainPath { template_path_id } => Self::RemoveTrainPath {
                    id: template_path_id,
                },
                F::RemoveSpaceTime { id_key } => Self::RemoveSpaceTime { id_key },
                F::SetSpaceTimeDuration {
                    id_key,
                    duration_sec,
                } => Self::SetSpaceTimeDuration {
                    id_key,
                    duration: duration_sec,
                },
            }
        }
    }
}

mod template_train_path {
    use crate::commands::edit::command::{
        TemplateTimelineElementEditCommand, TemplateTrainPathEditCommand,
    };

    use super::*;

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum TemplateTrainPathEditCommandForm {
        SetName {
            name: String,
        },
        SetTrainType {
            train_type: TrainType,
        },
        PushTimelineElement {
            name: String,
            segment_duration_sec: SecDelta,
            buffer_duration_sec: SecDelta,
        },
        InsertTimelineElement {
            index: usize,
            name: String,
            segment_duration_sec: SecDelta,
            buffer_duration_sec: SecDelta,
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
            command: TemplateTimelineElementEditCommandForm,
        },
    }
    impl TemplateTrainPathEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = TemplateTrainPathEditCommandForm;
            match self {
                F::SetName { .. } => "setName",
                F::SetTrainType { .. } => "setTrainType",
                F::PushTimelineElement { .. } => "pushTimelineElement",
                F::InsertTimelineElement { .. } => "insertTimelineElement",
                F::RemoveTimelineElement { .. } => "removeTimelineElement",
                F::ReorderTimelineElement { .. } => "reorderTimelineElement",
                F::EditTimelineElement { .. } => "editTimelineElement",
            }
        }
    }
    impl From<TemplateTrainPathEditCommandForm> for TemplateTrainPathEditCommand {
        fn from(form: TemplateTrainPathEditCommandForm) -> Self {
            type F = TemplateTrainPathEditCommandForm;
            match form {
                F::SetName { name } => Self::SetName { name },
                F::SetTrainType { train_type } => Self::SetTrainType { train_type },
                F::PushTimelineElement {
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                } => Self::PushTimelineElement {
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                },
                F::InsertTimelineElement {
                    index,
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                } => Self::InsertTimelineElement {
                    index,
                    name,
                    segment_duration_sec,
                    buffer_duration_sec,
                },
                F::RemoveTimelineElement { id_key } => Self::RemoveTimelineElement { id_key },
                F::ReorderTimelineElement {
                    from_index,
                    to_index,
                } => Self::ReorderTimelineElement {
                    from_index,
                    to_index,
                },
                F::EditTimelineElement { id_key, command } => Self::EditTimelineElement {
                    id_key,
                    command: command.into(),
                },
            }
        }
    }

    #[derive(Debug, Serialize, Deserialize, Clone, TS, PartialEq, Eq)]
    #[ts(export, export_to = "../../src/bindings/contracts.ts")]
    #[serde(tag = "kind", rename_all = "camelCase")]
    pub enum TemplateTimelineElementEditCommandForm {
        SetName { name: String },
        SetNote { note: String },
        DeleteNote,
        SegmentDuration { duration_sec: SecDelta },
        BufferDuration { duration_sec: SecDelta },
    }

    impl TemplateTimelineElementEditCommandForm {
        pub fn kind_str(&self) -> &'static str {
            type F = TemplateTimelineElementEditCommandForm;
            match self {
                F::SetName { .. } => "setName",
                F::SetNote { .. } => "setNote",
                F::DeleteNote => "deleteNote",
                F::SegmentDuration { .. } => "segmentDuration",
                F::BufferDuration { .. } => "bufferDuration",
            }
        }
    }
    impl From<TemplateTimelineElementEditCommandForm> for TemplateTimelineElementEditCommand {
        fn from(form: TemplateTimelineElementEditCommandForm) -> Self {
            type F = TemplateTimelineElementEditCommandForm;
            match form {
                F::SetName { name } => Self::SetName { name },
                F::SetNote { note } => Self::SetNote { note },
                F::DeleteNote => Self::DeleteNote,
                F::SegmentDuration {
                    duration_sec: duration,
                } => Self::SegmentDuration {
                    duration_sec: duration,
                },
                F::BufferDuration {
                    duration_sec: duration,
                } => Self::BufferDuration {
                    duration_sec: duration,
                },
            }
        }
    }
}
