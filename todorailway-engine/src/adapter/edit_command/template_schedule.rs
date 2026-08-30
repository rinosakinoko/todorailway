use todorailway_io::TodorailwayStore;
use todorailway_types::TemplateTrainPathId;

use crate::{EngineError, EngineOp, adapter::prepare_template_train_path_from_id};

use super::*;

pub(crate) async fn try_template_schedule_edit_command_contracts_into_core(
    command: cont::TemplateScheduleEditCommand,
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
) -> Result<core::EditCommandForTemplateSchedule, EngineError> {
    type C = cont::TemplateScheduleEditCommand;
    type Core = core::EditCommandForTemplateSchedule;

    let op = EngineOp::EditCommand;

    Ok(match command {
        C::SetName { name } => Core::SetName(name),
        C::SetNote { note } => Core::SetNote(note),
        C::DeleteNote => Core::DeleteNote,
        C::SetStartTime { start_time } => Core::SetStartTime(start_time),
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
            id: TemplateTrainPathId::from_uuid(id),
        },
        C::RemoveSpaceTime { id_key } => Core::RemoveSpaceTime { id_key },
        C::InsertTrainPath {
            template_path_id,
            index,
        } => Core::InsertTrainPath {
            index,
            path: prepare_template_train_path_from_id(store, template_path_id, op).await?,
        },
        C::PushTrainPath { template_path_id } => Core::PushTrainPath(
            prepare_template_train_path_from_id(store, template_path_id, op).await?,
        ),
        C::SetSpaceTimeDuration { id_key, duration } => Core::SetSpaceTimeDuration {
            id_key,
            duration: *duration,
        },
    })
}
