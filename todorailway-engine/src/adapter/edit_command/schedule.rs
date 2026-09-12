use todorailway_io::TodorailwayStore;
use todorailway_types::{TaskId, TimelineElementId, TrainPathId};

use crate::{EngineError, EngineOp, adapter::prepare_template_train_path_from_id};

use super::*;

pub(crate) async fn try_schedule_edit_command_contracts_into_core(
    command: cont::ScheduleEditCommand,
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
) -> Result<core::EditCommandForSchedule, EngineError> {
    type C = cont::ScheduleEditCommand;
    type Core = core::EditCommandForSchedule;

    let op = EngineOp::EditCommand;

    Ok(match command {
        C::PushTrainPathFromTemplate { template_path_id } => Core::PushTrainPathFromTemplate(
            prepare_template_train_path_from_id(store, template_path_id, op).await?,
        ),
        C::InsertTrainPathFromTemplate {
            index,
            template_path_id,
        } => Core::InsertTrainPathFromTemplate {
            index,
            template: prepare_template_train_path_from_id(store, template_path_id, op).await?,
        },
        C::SetName { name } => Core::SetName(name),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SetStartTime { start_time } => Core::SetStartTime(*start_time),
        C::PushTrainPath { name, train_type } => Core::PushTrainPath { name, train_type },
        C::InsertTrainPath {
            index,
            name,
            train_type,
        } => Core::InsertTrainPath {
            index,
            name,
            train_type,
        },

        C::PushSpaceTime {
            duration_sec: duration,
        } => Core::PushSpaceTime(*duration),
        C::InsertSpaceTime {
            index,
            duration_sec: duration,
        } => Core::InsertSpaceTime {
            index,
            duration: *duration,
        },
        C::ReorderTrainPath {
            from_index,
            to_index,
        } => Core::ReorderTrainPath {
            from_index,
            to_index,
        },

        C::RemoveTrainPath { id } => Core::RemoveTrainPath {
            id: TrainPathId::from_uuid(id),
        },
        C::RemoveSpaceTime { id_key } => Core::RemoveSpaceTime { id_key },
        C::EditTrainPath { id, command } => Core::EditTrainPath {
            id: TrainPathId::from_uuid(id),
            command: train_path_edit_command_contracts_into_core(command),
        },
        C::PushTask { title, element_id } => Core::PushTask {
            title,
            element_id: element_id.map(TimelineElementId::from_uuid),
        },
        C::InsertTask {
            index,
            title,
            element_id,
        } => Core::InsertTask {
            index,
            title,
            element_id: element_id.map(TimelineElementId::from_uuid),
        },
        C::ReorderTask {
            from_index,
            to_index,
        } => Core::ReorderTask {
            from_index,
            to_index,
        },
        C::RemoveTask { id } => Core::RemoveTask {
            id: TaskId::from_uuid(id),
        },
        C::EditTask { id, command } => Core::EditTask {
            id: TaskId::from_uuid(id),
            command: task_edit_command_contracts_into_core(command),
        },
        C::SetSpaceTimeDuration {
            id_key,
            duration_sec,
        } => Core::SetSpaceTimeDuration {
            id_key,
            duration: *duration_sec,
        },
    })
}
pub(crate) fn train_path_edit_command_contracts_into_core(
    command: cont::TrainPathEditCommand,
) -> core::EditCommandForTrainPath {
    type C = cont::TrainPathEditCommand;
    type Core = core::EditCommandForTrainPath;

    match command {
        C::SetName { name } => Core::SetName(name),
        C::SetTrainType { train_type } => Core::SetTrainType(train_type),
        C::PushTimelineElement {
            name,
            segment_duration_sec,
            buffer_duration_sec,
        } => Core::PushTimelineElement {
            name,
            segment: *segment_duration_sec,
            buffer: *buffer_duration_sec,
        },
        C::InsertTimelineElement {
            index,
            name,
            segment_duration_sec,
            buffer_duration_sec,
        } => Core::InsertTimelineElement {
            index,
            name,
            segment: *segment_duration_sec,
            buffer: *buffer_duration_sec,
        },
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => Core::ReorderTimelineElement {
            from_index,
            to_index,
        },
        C::RemoveTimelineElement { id } => Core::RemoveTimelineElement {
            id: TimelineElementId::from_uuid(id),
        },
        C::EditTimelineElement { id, command } => Core::EditTimelineElement {
            id: TimelineElementId::from_uuid(id),
            command: timeline_element_edit_command_contracts_into_core(command),
        },
    }
}

pub(crate) fn timeline_element_edit_command_contracts_into_core(
    command: cont::TimelineElementEditCommand,
) -> core::EditCommandForTimelineElement {
    type C = cont::TimelineElementEditCommand;
    type Core = core::EditCommandForTimelineElement;

    match command {
        C::SetName { name } => Core::SetName(name),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SegmentDuration {
            duration_sec: duration,
        } => Core::SegmentDuration(*duration),
        C::BufferDuration {
            duration_sec: duration,
        } => Core::BufferDuration(*duration),
    }
}

pub(crate) fn task_edit_command_contracts_into_core(
    command: cont::TaskEditCommand,
) -> core::EditCommandForTask {
    type C = cont::TaskEditCommand;
    type Core = core::EditCommandForTask;

    match command {
        C::SetTitle { title } => Core::SetTitle(title),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SetElement { element_id } => Core::SetElement(TimelineElementId::from_uuid(element_id)),
        C::DeleteElement => Core::DeleteElement,
    }
}
