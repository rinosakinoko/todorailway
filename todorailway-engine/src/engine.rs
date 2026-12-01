use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};
use todorailway_core::{
    dispatch_session::{CoreDispatchError, DispatchSession, DispatchSessionResponse},
    edit_session::EditSessionInitOption,
};
use todorailway_io::{ScheduleAndExecutionData, TodorailwayStore};
use todorailway_types::TaskId;
use tracing::instrument;

use crate::{
    EngineError,
    adapter::{
        persist_execution_delta, persist_execution_full, prepare_draft_schedule_from_id,
        prepare_draft_template_schedule_from_id, prepare_draft_template_train_path_from_id,
        prepare_schedule_from_id, prepare_template_schedule_from_id,
        prepare_template_train_path_from_id, try_io_execution_into_core,
        try_io_schedule_into_mapping, try_string_into_uuid,
    },
    engine::session::Session,
    error::{EngineOp, InvalidSequenceError, MapErrIntoEngine},
    info::{
        dispatch_session_info_from_core, edit_session_info_from_inspection,
        operation_info_with_dispatch_session, operation_info_with_edit_session,
        operation_info_with_no_session,
    },
};

mod impl_database;
mod impl_dispatch;
mod impl_edit;
mod session;

pub struct TodorailwayEngine {
    session: Option<Session>,
    store: Box<dyn TodorailwayStore + Send + Sync + 'static>,
}

impl TodorailwayEngine {
    pub fn new(store: Box<dyn TodorailwayStore + Send + Sync + 'static>) -> Self {
        Self {
            session: None,
            store,
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.get_operation_info.requested", skip(self),fields(layer = "engine"))]
    pub fn get_operation_info(&self) -> Result<OperationInfo, EngineError> {
        let Some(session) = self.session.as_ref() else {
            return Ok(operation_info_with_no_session());
        };

        match session {
            Session::Dispatch(core) => {
                let view = core
                    .view()
                    .map_err_into_engine(EngineOp::GetOperationInfo)?;
                let disp_info = dispatch_session_info_from_core(view);
                Ok(operation_info_with_dispatch_session(disp_info))
            }
            Session::Edit(core) => {
                let inspection = core.inspect();
                let edit_info = edit_session_info_from_inspection(inspection);
                Ok(operation_info_with_edit_session(edit_info))
            }
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_operation_command.requested", skip(self), fields(command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_operation_command(
        &mut self,
        command: OperationCommand,
    ) -> Result<OperationInfo, EngineError> {
        type C = OperationCommand;
        type EditInit = EditSessionInitOption;

        match command {
            C::InitDispatchSession { schedule_id } => self.init_dispatch_session(schedule_id).await,
            C::EditNewSchedule { name, start_time } => {
                self.init_edit_session(EditInit::NewSchedule {
                    name,
                    start_time: *start_time,
                })
                .await
            }
            C::EditNewTemplateSchedule { name, start_time } => {
                self.init_edit_session(EditInit::NewTemplateSchedule { name, start_time })
                    .await
            }
            C::EditNewTemplateTrainPath { name, train_type } => {
                self.init_edit_session(EditInit::NewTemplateTrainPath { name, train_type })
                    .await
            }
            C::EditDraftSchedule(draft_id) => {
                let map =
                    prepare_draft_schedule_from_id(&*self.store, draft_id, EngineOp::EditInit)
                        .await?;

                self.init_edit_session(EditInit::DraftSchedule(map)).await
            }
            C::EditDraftTemplateSchedule(draft_id) => {
                let map = prepare_draft_template_schedule_from_id(
                    &*self.store,
                    draft_id,
                    EngineOp::EditInit,
                )
                .await?;
                self.init_edit_session(EditInit::DraftTemplateSchedule(map))
                    .await
            }
            C::EditDraftTemplateTrainPath(draft_id) => {
                let map = prepare_draft_template_train_path_from_id(
                    &*self.store,
                    draft_id,
                    EngineOp::EditInit,
                )
                .await?;
                self.init_edit_session(EditInit::DraftTemplateTrainPath(map))
                    .await
            }
            C::EditNewScheduleFromTemplate(template_schedule_id, start) => {
                let map = prepare_template_schedule_from_id(
                    &*self.store,
                    template_schedule_id,
                    EngineOp::EditInit,
                )
                .await?;
                self.init_edit_session(EditInit::NewScheduleFromTemplate(map, start))
                    .await
            }
            C::ReEditSchedule(schedule_id) => {
                let draft_id = self
                    .store
                    .find_draft_id_by_schedule_id(&schedule_id.to_string())
                    .await
                    .map_err_into_engine(EngineOp::EditInit)?;

                if let Some(draft_id) = draft_id {
                    let draft_id = try_string_into_uuid(draft_id, "draft_id")?;
                    let draft =
                        prepare_draft_schedule_from_id(&*self.store, draft_id, EngineOp::EditInit)
                            .await?;
                    self.init_edit_session(EditInit::DraftSchedule(draft)).await
                } else {
                    let map =
                        prepare_schedule_from_id(&*self.store, schedule_id, EngineOp::EditInit)
                            .await?;
                    self.init_edit_session(EditInit::ReEditSchedule(map)).await
                }
            }
            C::ReEditTemplateTrainPath(template_path_id) => {
                let draft_id = self
                    .store
                    .find_draft_id_by_template_train_path_id(&template_path_id.to_string())
                    .await
                    .map_err_into_engine(EngineOp::EditInit)?;

                if let Some(draft_id) = draft_id {
                    let draft_id = try_string_into_uuid(draft_id, "draft_id")?;
                    let draft = prepare_draft_template_train_path_from_id(
                        &*self.store,
                        draft_id,
                        EngineOp::EditInit,
                    )
                    .await?;
                    self.init_edit_session(EditInit::DraftTemplateTrainPath(draft))
                        .await
                } else {
                    let map = prepare_template_train_path_from_id(
                        &*self.store,
                        template_path_id,
                        EngineOp::EditInit,
                    )
                    .await?;
                    self.init_edit_session(EditInit::ReEditTemplateTrainPath(map))
                        .await
                }
            }
        }
    }

    fn session_mut(&mut self) -> Result<&mut Session, InvalidSequenceError> {
        self.session
            .as_mut()
            .ok_or(InvalidSequenceError::SessionDoesNotExist)
    }

    fn take_session(&mut self) -> Result<Session, InvalidSequenceError> {
        std::mem::take(&mut self.session).ok_or(InvalidSequenceError::SessionDoesNotExist)
    }
}
