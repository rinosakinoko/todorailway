use todorailway_io::TodorailwayStore;
use todorailway_types::TimelineElementId;
use uuid::Uuid;

use crate::{
    EngineError, EngineOp, adapter::try_template_train_path_io_into_mapping,
    error::MapErrIntoEngine,
};

use super::*;

pub(crate) async fn schedule_edit_command_contracts_into_core(
    command: cont::ScheduleEditCommand,
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
) -> Result<core::EditCommandForSchedule, EngineError> {
    type C = cont::ScheduleEditCommand;
    type Core = core::EditCommandForSchedule;

    let op = EngineOp::EditCommand;

    Ok(match command {
        C::PushTrainPathFromTemplate { template_path_id } => Core::PushTrainPathFromTemplate(
            prepare_template_train_path_for_insertion(store, template_path_id, op).await?,
        ),
        C::InsertTrainPathFromTemplate {
            index,
            template_path_id,
        } => Core::InsertTrainPathFromTemplate {
            index,
            template: prepare_template_train_path_for_insertion(store, template_path_id, op)
                .await?,
        },
        C::SetName { name } => Core::SetName(name),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SetStartTime { start_time } => Core::SetStartTime(start_time),
        C::PushTrainPath => Core::PushTrainPath,
        C::InsertTrainPath { index } => Core::InsertTrainPath { index },

        C::PushSpaceTime { duration } => Core::PushSpaceTime(duration),
        C::InsertSpaceTime { index, duration } => Core::InsertSpaceTime { index, duration },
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
        C::PushTask => Core::PushTask,
        C::InsertTask { index } => Core::InsertTask { index },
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
    }
}

pub(crate) fn timeline_element_edit_command_contracts_into_core(
    command: cont::TimelineElementEditCommand,
) -> core::EditCommandForTimelineElement {
    type C = cont::TimelineElementEditCommand;
    type Core = core::EditCommandForTimelineElement;

    match command {
        C::Name { name } => Core::Name(name),
        C::Note { note } => Core::Note(note),
        C::DeleteNote => Core::DeleteNote,
        C::SegmentDuration { duration } => Core::SegmentDuration(duration),
        C::BufferDuration { duration } => Core::BufferDuration(duration),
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

async fn prepare_template_train_path_for_insertion(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    template_train_path_id: Uuid,
    op: EngineOp,
) -> Result<core::TemplateTrainPathRestoreMap, EngineError> {
    let io = store
        .load_template_train_path(&template_train_path_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_template_train_path_io_into_mapping(io)?)
}
