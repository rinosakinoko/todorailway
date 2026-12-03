use uuid::Uuid;

use super::*;
impl TodorailwayEngine {
    pub(super) async fn init_dispatch_session(
        &mut self,
        schedule_id: Uuid,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchInit;
        if self.session.is_some() {
            return Err(InvalidSequenceError::AnotherSessionAlreadyExists.into_engine_error(op));
        }

        let init_data = self
            .store
            .load_dispatch_session_init(&schedule_id.to_string())
            .await
            .map_err_into_engine(op)?;

        let session = match init_data {
            ScheduleAndExecutionData {
                schedule,
                execution: Some(meta),
            } => {
                tracing::info!(
                    event = "engine.init_dispatch_session.completed",
                    status = "restored_session_started"
                );
                let schedule = try_io_schedule_into_mapping(schedule)?;
                let execution = try_io_execution_into_core(meta.0, meta.1)?;
                Session::restore_dispatch(schedule, execution).map_err_into_engine(op)?
            }
            ScheduleAndExecutionData { schedule, .. } => {
                tracing::info!(
                    event = "engine.init_dispatch_session.completed",
                    status = "new_session_started"
                );
                let schedule = try_io_schedule_into_mapping(schedule)?;
                Session::new_dispatch(schedule).map_err_into_engine(op)?
            }
        };
        let session_info = match &session {
            Session::Dispatch(core) => {
                let view = core.view().map_err_into_engine(op)?;
                dispatch_session_info_from_core(view)
            }
            _ => unreachable!(),
        };

        self.session = Some(session);

        Ok(operation_info_with_dispatch_session(session_info))
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_dispatch_command.requested", skip(self), fields( command = %command.kind_str(), layer = "engine"))]
    pub async fn apply_dispatch_command(
        &mut self,
        command: DispatchCommand,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchCommand;
        match command {
            DispatchCommand::Progress { now } => {
                self.apply_dispatch_mutation(|core| core.progress(*now))
                    .await
            }
            DispatchCommand::CompleteTask { task_id, now } => {
                self.apply_dispatch_mutation(|core| {
                    core.complete_task(TaskId::from_uuid(task_id), *now)
                })
                .await
            }
            DispatchCommand::TemporarilyClose => self.close_dispatch_session().await,

            DispatchCommand::Terminate => {
                let session = self.take_session().map_err_into_engine(op)?;

                let disp_core = session.into_dispatch_core().map_err_into_engine(op)?;

                let schedule_key = disp_core.schedule_key();

                let (_, e) = disp_core.close();

                let (meta, events) = persist_execution_full(e);

                self.store
                    .apply_dispatch_persistence_request(meta, events)
                    .await
                    .map_err_into_engine(op)?;
                self.store
                    .archive_schedule(&schedule_key.id().to_string(), None)
                    .await
                    .map_err_into_engine(op)?;

                Ok(operation_info_with_no_session())
            }
        }
    }

    pub(super) async fn apply_dispatch_mutation(
        &mut self,
        f: impl FnOnce(&mut DispatchSession) -> Result<DispatchSessionResponse, CoreDispatchError>,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchCommand;

        let disp_core = self
            .session_mut()
            .map_err_into_engine(op)?
            .dispatch_core_mut()
            .map_err_into_engine(op)?;

        let DispatchSessionResponse {
            view,
            execution,
            events_delta: deltas,
        } = f(disp_core).map_err_into_engine(op)?;

        let (meta, events) = persist_execution_delta(deltas, &execution);

        self.store
            .apply_dispatch_persistence_request(meta, events)
            .await
            .map_err_into_engine(op)?;

        let session_info = dispatch_session_info_from_core(view);
        Ok(operation_info_with_dispatch_session(session_info))
    }

    pub(super) async fn close_dispatch_session(&mut self) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchCommand;
        let session = self.take_session().map_err_into_engine(op)?;
        let disp_core = session.into_dispatch_core().map_err_into_engine(op)?;

        let (_, execution) = disp_core.close();
        let (meta, events) = persist_execution_full(execution);
        self.store
            .apply_dispatch_persistence_request(meta, events)
            .await
            .map_err_into_engine(op)?;

        Ok(operation_info_with_no_session())
    }
}
