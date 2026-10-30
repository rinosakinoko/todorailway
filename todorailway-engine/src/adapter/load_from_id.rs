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

use todorailway_core::models as core;

pub(crate) async fn prepare_template_train_path_from_id(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    template_train_path_id: Uuid,
    op: EngineOp,
) -> Result<core::TemplateTrainPathRestoreMap, EngineError> {
    let io = store
        .load_template_train_path(&template_train_path_id.to_string())
        .await
        .map_err_into_engine(op)?;

    try_template_train_path_io_into_mapping(io)
}

pub(crate) async fn prepare_draft_schedule_from_id(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    draft_schedule_id: Uuid,
    op: EngineOp,
) -> Result<core::DraftScheduleMapping, EngineError> {
    let io = store
        .load_draft_schedule(&draft_schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    try_draft_schedule_io_into_mapping(io)
}

pub(crate) async fn prepare_draft_template_schedule_from_id(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    draft_template_schedule_id: Uuid,
    op: EngineOp,
) -> Result<core::DraftTemplateScheduleRestoreMap, EngineError> {
    let io = store
        .load_draft_template_schedule(&draft_template_schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    try_draft_template_schedule_io_into_mapping(io)
}

pub(crate) async fn prepare_draft_template_train_path_from_id(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    draft_template_train_path_id: Uuid,
    op: EngineOp,
) -> Result<core::DraftTemplateTrainPathMapping, EngineError> {
    let io = store
        .load_draft_template_train_path(&draft_template_train_path_id.to_string())
        .await
        .map_err_into_engine(op)?;

    try_draft_template_train_path_io_into_mapping(io)
}

pub(crate) async fn prepare_template_schedule_from_id(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    template_schedule_id: Uuid,
    op: EngineOp,
) -> Result<core::TemplateScheduleRestoreMap, EngineError> {
    let io = store
        .load_template_schedule(&template_schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    try_template_schedule_io_into_mapping(io)
}

pub(crate) async fn prepare_schedule_from_id(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    schedule_id: Uuid,
    op: EngineOp,
) -> Result<core::ScheduleMapping, EngineError> {
    let io = store
        .load_schedule(&schedule_id.to_string())
        .await
        .map_err_into_engine(op)?;

    try_io_schedule_into_mapping(io)
}
