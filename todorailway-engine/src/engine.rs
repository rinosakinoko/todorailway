use std::collections::HashMap;

use chrono::{DateTime, Utc};
use todorailway_contracts::{DispatchCommand, OperationCommand, OperationInfo};
use todorailway_core::{
    CoreError,
    dispatch_session::{CoreDispatchSession, CoreDispatchSessionResponse},
};
use todorailway_io::{DispatchSessionInitData, TodorailwayStore};
use todorailway_types::TaskId;
use tracing::instrument;
use uuid::Uuid;

use crate::{
    EngineError,
    adapter::{
        core_to_io::core_persistence_request_into_io,
        io_to_core::{io_schedule_into_raw, try_io_restore_triplet_into_core},
    },
    engine::session::Session,
    error::InvalidSequenceError,
    info::{
        dispatch_session_info_from_core, operation_info_with_dispatch_session,
        operation_info_with_no_session,
    },
};

mod session;

pub struct TodorailwayEngine {
    session: Option<Session>,
    store: Box<dyn TodorailwayStore>,
    // todo: 肥大化時の対策をすべし。
    // また、同一command_idで“別コマンド内容”が来たらエラーで返す。
    processed_commands: HashMap<Uuid, Result<OperationInfo, EngineError>>,
}

impl TodorailwayEngine {
    pub fn new(store: Box<dyn TodorailwayStore>) -> Self {
        Self {
            session: None,
            store,
            processed_commands: HashMap::new(),
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.get_operation_info.requested", skip(self),fields(layer = "engine"))]
    pub fn get_operation_info(&self) -> Result<OperationInfo, EngineError> {
        let Some(session) = self.session.as_ref() else {
            return Ok(operation_info_with_no_session());
        };

        match session {
            Session::Dispatch(core) => {
                let view = core.view()?;
                let disp_info = dispatch_session_info_from_core(view);
                Ok(operation_info_with_dispatch_session(disp_info))
            }
            _ => unimplemented!(),
        }
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_operation_command.requested", skip(self), fields(%command_id, command = %command.kind(), layer = "engine"))]
    pub async fn apply_operation_command(
        &mut self,
        command: OperationCommand,
        command_id: Uuid,
    ) -> Result<OperationInfo, EngineError> {
        if let Some(result) = self.processed_commands.get(&command_id) {
            tracing::warn!(
                event = "engine.apply_operation_command.duplicate_command",
                 %command_id,
            );
            return result.clone();
        }

        let op_info = match command {
            OperationCommand::InitDispatchSessionLatest { now } => {
                self.init_dispatch_session_latest(now).await
            }
        };

        self.processed_commands.insert(command_id, op_info.clone());
        op_info
    }

    async fn init_dispatch_session_latest(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<OperationInfo, EngineError> {
        if self.session.is_some() {
            return Err(InvalidSequenceError::AnotherSessionAlreadyExists.into());
        }

        let init_data = self.store.load_dispatch_session_init_latest(now).await?;

        let session = match init_data {
            // todo: これは仮実装
            DispatchSessionInitData::NoSchedule => {
                return Err(EngineError::Unimplemented {
                    details: "スケジュールが見つからない場合の処理は未実装です。".to_string(),
                });
            }
            DispatchSessionInitData::ScheduleWithoutRestoration(schedule) => {
                tracing::info!(
                    event = "engine.init_dispatch_session_latest.completed",
                    status = "new_session_started"
                );
                let schedule = io_schedule_into_raw(schedule);
                Session::new_dispatch(schedule)?
            }
            DispatchSessionInitData::Restorable(triplet) => {
                tracing::info!(
                    event = "engine.init_dispatch_session_latest.completed",
                    status = "restored_session_started"
                );
                // todo: 復元の整合性が取れないときは、警告を返すとともに、rawscheduleから新規セッションを開始するようにする。
                let triplet = try_io_restore_triplet_into_core(triplet)?;
                Session::restore_dispatch(triplet)?
            }
        };
        let session_info = match &session {
            Session::Dispatch(core) => {
                let view = core.view()?;
                dispatch_session_info_from_core(view)
            }
            _ => unreachable!(),
        };

        self.session = Some(session);

        Ok(operation_info_with_dispatch_session(session_info))
    }

    #[instrument(level = tracing::Level::INFO, name = "engine.apply_dispatch_command.requested", skip(self), fields(%command_id, command = %command.kind(), layer = "engine"))]
    pub async fn apply_dispatch_command(
        &mut self,
        command: DispatchCommand,
        command_id: Uuid,
    ) -> Result<OperationInfo, EngineError> {
        if let Some(result) = self.processed_commands.get(&command_id) {
            tracing::warn!(
                event = "apply_dispatch_command.duplicate_command.detected",
                 %command_id,
                 command = %command.kind(),
            );
            return result.clone();
        }
        let op_info = match command {
            DispatchCommand::Start { now } => {
                self.apply_dispatch_mutation(|core| core.start(now)).await
            }
            DispatchCommand::Next { now } => {
                self.apply_dispatch_mutation(|core| core.next(now)).await
            }
            DispatchCommand::CompleteTask { task_id, now } => {
                self.apply_dispatch_mutation(|core| core.complete_task(TaskId::new(task_id), now))
                    .await
            }
            DispatchCommand::TemporarilyClose => self.close_dispatch_session().await,

            DispatchCommand::Terminate => {
                let session = self.close_session()?;
                let disp_core = session.into_dispatch_core()?;
                let schedule_key = disp_core.schedule_key();
                let req = disp_core.close();
                let req = core_persistence_request_into_io(req);
                self.store.apply_persistence_request(req).await?;
                self.store.archive_instance_schedule(schedule_key).await?;

                Ok(operation_info_with_no_session())
            }
        };
        self.processed_commands.insert(command_id, op_info.clone());
        op_info
    }

    async fn apply_dispatch_mutation(
        &mut self,
        f: impl FnOnce(&mut CoreDispatchSession) -> Result<CoreDispatchSessionResponse, CoreError>,
    ) -> Result<OperationInfo, EngineError> {
        let disp_core = self.session_mut()?.dispatch_core_mut()?;
        let (view, req) = f(disp_core)?;

        let req = core_persistence_request_into_io(req);
        self.store.apply_persistence_request(req).await?;

        let session_info = dispatch_session_info_from_core(view);
        Ok(operation_info_with_dispatch_session(session_info))
    }

    async fn close_dispatch_session(&mut self) -> Result<OperationInfo, EngineError> {
        let session = self.close_session()?;
        let disp_core = session.into_dispatch_core()?;
        let req = disp_core.close();
        let req = core_persistence_request_into_io(req);
        self.store.apply_persistence_request(req).await?;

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
