use todorailway_contracts as cont;
use todorailway_core::edit_session::{self as core, CoreEditSession};
use todorailway_io::{DeleteOpType, SaveOpType, UpsertOpType};

use crate::{
    adapter::{
        template_train_path_edit_command_contracts_into_core, try_draft_schedule_mapping_into_io,
        try_draft_template_schedule_mapping_into_io, try_draft_template_train_path_mapping_into_io,
        try_schedule_edit_command_contracts_into_core, try_schedule_mapping_into_io,
        try_template_schedule_edit_command_contracts_into_core,
        try_template_schedule_mapping_into_io, try_template_train_path_mapping_into_io,
    },
    info::{edit_session_info_from_inspection, operation_info_with_edit_session},
};

use super::*;

impl TodorailwayEngine {
    pub(crate) async fn init_edit_session(
        &mut self,
        init_opt: core::EditSessionInitOption,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::EditInit;
        if self.session.is_some() {
            return Err(InvalidSequenceError::AnotherSessionAlreadyExists.into_engine_error(op));
        };

        let init_opt_kind = init_opt.kind_str();
        let (session, inspection, persist_req) = {
            let (s, req) = CoreEditSession::new(init_opt).map_err_into_engine(op)?;
            let inspection = s.inspect();
            (Session::Edit(s.into()), inspection, req)
        };

        self.session = Some(session);
        let info = {
            let info = edit_session_info_from_inspection(inspection);
            operation_info_with_edit_session(info)
        };

        apply_persist_request(&*self.store, persist_req, op).await?;

        tracing::info!(
            event = "engine.init_edit_session.completed",
            status = %init_opt_kind,
        );

        Ok(info)
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_edit_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_edit_command(
        &mut self,
        command: cont::EditCommand,
    ) -> Result<OperationInfo, EngineError> {
        type C = cont::EditCommand;
        let op = EngineOp::EditCommand;

        let (persist_req, inspection) = match command {
            C::Finalize => {
                let session = self
                    .take_session()
                    .map_err_into_engine(op)?
                    .into_edit_core()
                    .map_err_into_engine(op)?;
                let persist_req = session.finalize().map_err_into_engine(op)?;
                apply_persist_request(&*self.store, persist_req, op).await?;
                return Ok(operation_info_with_no_session());
            }
            C::Close => {
                self.take_session().map_err_into_engine(op)?;
                return Ok(operation_info_with_no_session());
            }
            C::Schedule(c) => {
                let session = require_edit_session(&mut self.session, op)?;
                let cmd = try_schedule_edit_command_contracts_into_core(c, &*self.store).await?;
                let res = session.edit_schedule(cmd).map_err_into_engine(op)?;
                (res.persistence_request, res.draft)
            }
            C::TemplateSchedule(c) => {
                let session = require_edit_session(&mut self.session, op)?;
                let cmd =
                    try_template_schedule_edit_command_contracts_into_core(c, &*self.store).await?;
                let res = session
                    .edit_template_schedule(cmd)
                    .map_err_into_engine(op)?;
                (res.persistence_request, res.draft)
            }
            C::TemplateTrainPath(c) => {
                let session = require_edit_session(&mut self.session, op)?;
                let cmd = template_train_path_edit_command_contracts_into_core(c);
                let res = session
                    .edit_template_train_path(cmd)
                    .map_err_into_engine(op)?;
                (res.persistence_request, res.draft)
            }
        };

        apply_persist_request(&*self.store, persist_req, op).await?;

        let info = {
            let info = edit_session_info_from_inspection(inspection);
            operation_info_with_edit_session(info)
        };

        Ok(info)
    }
}

fn require_edit_session(
    session: &mut Option<Session>,
    op: EngineOp,
) -> Result<&mut CoreEditSession, EngineError> {
    match session {
        Some(Session::Edit(s)) => Ok(s),
        Some(Session::Dispatch(_)) => Err(InvalidSequenceError::UnexpectedSession {
            expected: "edit",
            found: "dispatch",
        }
        .into_engine_error(op)),
        None => Err(InvalidSequenceError::UnexpectedSession {
            expected: "edit",
            found: "none",
        }
        .into_engine_error(op)),
    }
}

async fn apply_persist_request(
    store: &(dyn TodorailwayStore + Send + Sync + 'static),
    req: core::EditPersistenceRequest,
    engine_op: EngineOp,
) -> Result<(), EngineError> {
    for op in req.ops() {
        type O = core::EditPersistOp;
        match op {
            O::UpsertDraftSchedule { draft } => {
                let io = try_draft_schedule_mapping_into_io(draft)?;
                store.upsert(UpsertOpType::DraftSchedule(io)).await
            }
            O::UpsertDraftTemplateSchedule { draft } => {
                let io = try_draft_template_schedule_mapping_into_io(draft)?;
                store.upsert(UpsertOpType::DraftTemplateSchedule(io)).await
            }
            O::UpsertDraftTemplateTrainPath { draft } => {
                let io = try_draft_template_train_path_mapping_into_io(draft)?;
                store.upsert(UpsertOpType::DraftTemplateTrainPath(io)).await
            }
            O::SaveSchedule { schedule } => {
                let io = try_schedule_mapping_into_io(schedule)?;
                store.save(SaveOpType::Schedule(io)).await
            }
            O::UpsertTemplateSchedule { schedule } => {
                let io = try_template_schedule_mapping_into_io(schedule)?;
                store.upsert(UpsertOpType::TemplateSchedule(io)).await
            }
            O::UpsertTemplateTrainPath { train_path } => {
                let io = try_template_train_path_mapping_into_io(train_path)?;
                store.upsert(UpsertOpType::TemplateTrainPath(io)).await
            }
            O::DeleteDraftSchedule { draft_id } => {
                store
                    .delete(DeleteOpType::DraftSchedule {
                        draft_schedule_id: draft_id.as_uuid().to_string(),
                    })
                    .await
            }
            O::DeleteDraftTemplateSchedule { draft_id } => {
                store
                    .delete(DeleteOpType::DraftTemplateSchedule {
                        draft_template_schedule_id: draft_id.as_uuid().to_string(),
                    })
                    .await
            }
            O::DeleteDraftTemplateTrainPath { draft_id } => {
                store
                    .delete(DeleteOpType::DraftTemplateTrainPath {
                        draft_template_train_path_id: draft_id.as_uuid().to_string(),
                    })
                    .await
            }
        }
        .map_err_into_engine(engine_op)?;
    }
    Ok(())
}
