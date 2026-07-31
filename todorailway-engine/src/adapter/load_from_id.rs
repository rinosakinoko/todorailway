use todorailway_io::TodorailwayStore;
use uuid::Uuid;

use crate::adapter::{
    try_draft_schedule_io_into_mapping, try_draft_template_schedule_io_into_mapping,
    try_draft_template_train_path_io_into_mapping, try_io_schedule_into_mapping,
    try_template_schedule_io_into_mapping,
};
use crate::{
    EngineError, EngineOp, adapter::try_template_train_path_io_into_mapping,
    error::MapErrIntoEngine,
};
use todorailway_core::edit_session as core_e;
use todorailway_core::models as core_m;

pub(crate) async fn prepare_template_train_path_from_id(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    template_train_path_id: Uuid,
    op: EngineOp,
) -> Result<core_e::TemplateTrainPathRestoreMap, EngineError> {
    let io = store
        .load_template_train_path(&template_train_path_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_template_train_path_io_into_mapping(io)?)
}

pub(crate) async fn prepare_draft_schedule_from_id(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    draft_schedule_id: Uuid,
    op: EngineOp,
) -> Result<core_e::DraftScheduleMapping, EngineError> {
    let io = store
        .load_draft_schedule(&draft_schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_draft_schedule_io_into_mapping(io)?)
}

pub(crate) async fn prepare_draft_template_schedule_from_id(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    draft_template_schedule_id: Uuid,
    op: EngineOp,
) -> Result<core_e::DraftTemplateScheduleRestoreMap, EngineError> {
    let io = store
        .load_draft_template_schedule(&draft_template_schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_draft_template_schedule_io_into_mapping(io)?)
}

pub(crate) async fn prepare_draft_template_train_path_from_id(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    draft_template_train_path_id: Uuid,
    op: EngineOp,
) -> Result<core_e::DraftTemplateTrainPathMapping, EngineError> {
    let io = store
        .load_draft_template_train_path(&draft_template_train_path_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_draft_template_train_path_io_into_mapping(io)?)
}

pub(crate) async fn prepare_template_schedule_from_id(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    template_schedule_id: Uuid,
    op: EngineOp,
) -> Result<core_e::TemplateScheduleRestoreMap, EngineError> {
    let io = store
        .load_template_schedule(&template_schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_template_schedule_io_into_mapping(io)?)
}

pub(crate) async fn prepare_schedule_from_id(
    store: &Box<dyn TodorailwayStore + Send + Sync + 'static>,
    schedule_id: Uuid,
    op: EngineOp,
) -> Result<core_m::ScheduleMapping, EngineError> {
    let io = store
        .load_schedule(&schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    Ok(try_io_schedule_into_mapping(io)?)
}
