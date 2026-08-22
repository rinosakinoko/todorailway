use super::*;
impl TodorailwayEngine {
    pub(super) async fn init_dispatch_session_next_available(
        &mut self,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchInit;
        if self.session.is_some() {
            return Err(InvalidSequenceError::AnotherSessionAlreadyExists.into_engine_error(op));
        }

        let init_data = self
            .store
            .load_next_available_dispatch_session_init()
            .await
            .map_err_into_engine(op)?;

        let session = match init_data {
            // todo: これは仮実装
            DispatchSessionInitData::NoSchedule => {
                return Err(UnimplementedError {
                    details: "スケジュールが見つからない場合の処理は未実装です。".to_string(),
                }
                .into_engine_error(op));
            }
            DispatchSessionInitData::ScheduleWithoutRestoration(schedule) => {
                tracing::info!(
                    event = "engine.init_dispatch_session_next_available.completed",
                    status = "new_session_started"
                );
                let schedule = try_io_schedule_into_mapping(schedule)?;
                Session::new_dispatch(schedule).map_err_into_engine(op)?
            }
            DispatchSessionInitData::Restorable(triplet) => {
                tracing::info!(
                    event = "engine.init_dispatch_session_next_available.completed",
                    status = "restored_session_started"
                );
                // todo: 復元の整合性が取れないときは、警告を返すとともに、rawscheduleから新規セッションを開始するようにする。
                let triplet = try_io_restore_triplet_into_core(triplet)?;
                Session::restore_dispatch(triplet).map_err_into_engine(op)?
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
            DispatchCommand::Start { now } => {
                self.apply_dispatch_mutation(|core| core.progress(*now))
                    .await
            }
            DispatchCommand::Next { now } => {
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

                let req = disp_core.close();

                let req = try_core_persistence_request_into_io(req)?;

                self.store
                    .apply_dispatch_persistence_request(req)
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

        let (view, req) = f(disp_core).map_err_into_engine(op)?;

        let req = try_core_persistence_request_into_io(req)?;

        self.store
            .apply_dispatch_persistence_request(req)
            .await
            .map_err_into_engine(op)?;

        let session_info = dispatch_session_info_from_core(view);
        Ok(operation_info_with_dispatch_session(session_info))
    }

    pub(super) async fn close_dispatch_session(&mut self) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchCommand;
        let session = self.take_session().map_err_into_engine(op)?;
        let disp_core = session.into_dispatch_core().map_err_into_engine(op)?;

        let req = disp_core.close();
        let req = try_core_persistence_request_into_io(req)?;
        self.store
            .apply_dispatch_persistence_request(req)
            .await
            .map_err_into_engine(op)?;

        Ok(operation_info_with_no_session())
    }
}
