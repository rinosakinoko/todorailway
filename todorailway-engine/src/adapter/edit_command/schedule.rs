use todorailway_io::TodorailwayStore;
use todorailway_types::TimelineElementId;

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
        C::PushTrainPath => Core::PushTrainPath,
        C::InsertTrainPath { index } => Core::InsertTrainPath { index },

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
        C::RemoveFromTrainPaths { index } => Core::RemoveFromTrainPaths { index },
        C::EditTrainPath { index, command } => Core::EditTrainPath {
            index,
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
        C::RemoveTask { index } => Core::RemoveTask { index },
        C::EditTask { index, command } => Core::EditTask {
            index,
            command: task_edit_command_contracts_into_core(command),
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
        C::PushTimelineElement => Core::PushTimelineElement,
        C::InsertTimelineElement { index } => Core::InsertTimelineElement { index },
        C::ReorderTimelineElement {
            from_index,
            to_index,
        } => Core::ReorderTimelineElement {
            from_index,
            to_index,
        },
        C::RemoveTimelineElement { index } => Core::RemoveTimelineElement { index },
        C::EditTimelineElement { index, command } => Core::EditTimelineElement {
            index,
            command: timeline_element_edit_command_contracts_into_core(command),
        },
        C::SetSpaceTime { duration_sec } => Core::SetSpaceTime {
            duration: *duration_sec,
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
