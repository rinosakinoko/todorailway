use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};
use todorailway_core::{
    CoreError,
    dispatch_session::{CoreDispatchSession, CoreDispatchSessionResponse},
};
use todorailway_io::{DispatchSessionInitData, TodorailwayStore};
use todorailway_types::TaskId;
use tracing::instrument;

use crate::{
    EngineError,
    adapter::{
        core_to_io::try_core_persistence_request_into_io,
        io_to_core::{try_io_restore_triplet_into_core, try_io_schedule_into_raw},
    },
    engine::session::Session,
    error::{EngineOp, InvalidSequenceError, MapErrIntoEngine, UnimplementedError},
    info::{
        dispatch_session_info_from_core, operation_info_with_dispatch_session,
        operation_info_with_no_session,
    },
};

mod session;

pub struct TodorailwayEngine {
    session: Option<Session>,
    store: Box<dyn TodorailwayStore>,
}

impl TodorailwayEngine {
    pub fn new(store: Box<dyn TodorailwayStore>) -> Self {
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
            _ => unimplemented!(),
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_operation_command.requested", skip(self), fields(command = %command.kind(), layer = "engine"))]
    pub async fn apply_operation_command(
        &mut self,
        command: OperationCommand,
    ) -> Result<OperationInfo, EngineError> {
        match command {
            OperationCommand::InitDispatchSessionNextAvailable => {
                self.init_dispatch_session_next_available().await
            }
        }
    }

    async fn init_dispatch_session_next_available(&mut self) -> Result<OperationInfo, EngineError> {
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
                let schedule = try_io_schedule_into_raw(schedule)?;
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

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_dispatch_command.requested", skip(self), fields( command = %command.kind(), layer = "engine"))]
    pub async fn apply_dispatch_command(
        &mut self,
        command: DispatchCommand,
    ) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchCommand;
        match command {
            DispatchCommand::Start { now } => {
                self.apply_dispatch_mutation(|core| core.start(now)).await
            }
            DispatchCommand::Next { now } => {
                self.apply_dispatch_mutation(|core| core.next(now)).await
            }
            DispatchCommand::CompleteTask { task_id, now } => {
                self.apply_dispatch_mutation(|core| {
                    core.complete_task(TaskId::from_uuid(task_id), now)
                })
                .await
            }
            DispatchCommand::TemporarilyClose => self.close_dispatch_session().await,

            DispatchCommand::Terminate => {
                let session = self.close_session().map_err_into_engine(op)?;

                let disp_core = session.into_dispatch_core().map_err_into_engine(op)?;

                let schedule_key = disp_core.schedule_key();

                let req = disp_core.close();

                let req = try_core_persistence_request_into_io(req)?;

                self.store
                    .apply_persistence_request(req)
                    .await
                    .map_err_into_engine(op)?;
                self.store
                    .archive_instance_schedule(
                        &schedule_key.id().to_string(),
                        schedule_key.version_value(),
                    )
                    .await
                    .map_err_into_engine(op)?;

                Ok(operation_info_with_no_session())
            }
        }
    }

    async fn apply_dispatch_mutation(
        &mut self,
        f: impl FnOnce(&mut CoreDispatchSession) -> Result<CoreDispatchSessionResponse, CoreError>,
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
            .apply_persistence_request(req)
            .await
            .map_err_into_engine(op)?;

        let session_info = dispatch_session_info_from_core(view);
        Ok(operation_info_with_dispatch_session(session_info))
    }

    async fn close_dispatch_session(&mut self) -> Result<OperationInfo, EngineError> {
        let op = EngineOp::DispatchCommand;
        let session = self.close_session().map_err_into_engine(op)?;
        let disp_core = session.into_dispatch_core().map_err_into_engine(op)?;

        let req = disp_core.close();
        let req = try_core_persistence_request_into_io(req)?;
        self.store
            .apply_persistence_request(req)
            .await
            .map_err_into_engine(op)?;

        Ok(operation_info_with_no_session())
    }

    fn session_mut(&mut self) -> Result<&mut Session, InvalidSequenceError> {
        self.session
            .as_mut()
            .ok_or(InvalidSequenceError::SessionDoesNotExist)
    }

    fn close_session(&mut self) -> Result<Session, InvalidSequenceError> {
        std::mem::take(&mut self.session).ok_or(InvalidSequenceError::SessionDoesNotExist)
    }
}
