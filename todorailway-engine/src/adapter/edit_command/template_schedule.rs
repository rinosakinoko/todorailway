use todorailway_io::TodorailwayStore;

use uuid::Uuid;

use crate::{
    EngineError, EngineOp, adapter::try_template_train_path_io_into_mapping,
    error::MapErrIntoEngine,
};

use super::*;

pub(crate) async fn try_template_schedule_edit_command_contracts_into_core(
    command: cont::TemplateScheduleEditCommand,
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
) -> Result<core::EditCommandForTemplateSchedule, EngineError> {
    type C = cont::TemplateScheduleEditCommand;
    type Core = core::EditCommandForTemplateSchedule;

    let op = EngineOp::EditCommand;

    Ok(match command {
        C::SetName { name } => Core::SetName(name),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SetStartTime { start_time } => Core::SetStartTime(start_time),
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
        C::InsertTrainPath {
            template_path_id,
            index,
        } => Core::InsertTrainPath {
            index,
            path: prepare_template_train_path_for_insertion(store, template_path_id, op).await?,
        },
        C::PushTrainPath { template_path_id } => Core::PushTrainPath(
            prepare_template_train_path_for_insertion(store, template_path_id, op).await?,
        ),
    })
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
