use chrono::{DateTime, Utc};
use todorailway_contracts::{
    DispatchCommand, OperationCommandCandidate, OperationInfo, SessionInfo,
};
use todorailway_io::{DispatchSessionInitData, PersistenceRequest, TodorailwayStore};
use todorailway_types::TaskId;

use crate::{
    EngineError,
    adapter::{
        core_to_io::core_persistence_request_into_io,
        disp_session_info::dispatch_session_info_from_core,
        io_to_core::{io_schedule_into_raw, try_io_restore_triplet_into_core},
        operation_info::operation_info_with_dispatch_session_info,
    },
    engine::session::Session,
    error::InvalidSequenceError,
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

    pub async fn init_dispatch_session_latest(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<OperationInfo, EngineError> {
        if self.session.is_some() {
            tracing::error!("セッションはすでに初期化されています。");
            return Err(InvalidSequenceError::AnotherSessionAlreadyExists.into());
        }

        let init_data = self.store.load_dispatch_session_init_latest(now).await?;

        let session = match init_data {
            // todo: これは仮実装
            DispatchSessionInitData::NoSchedule => {
                tracing::info!("Scheduleが存在しない場合の処理が未実装です。");
                return Err(EngineError::Internal {
                    details: "スケジュールが見つからない場合の処理は未実装です。".to_string(),
                });
            }
            DispatchSessionInitData::ScheduleWithoutRestoration(schedule) => {
                tracing::info!("最新のスケジュールを読み込んでDispatchセッションを開始します。");
                let schedule = io_schedule_into_raw(schedule);
                Session::new_dispatch(schedule)?
            }
            DispatchSessionInitData::Restorable(triplet) => {
                tracing::info!("復元用トリプレットを読み込んでDispatchセッションを開始します。");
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

        Ok(operation_info_with_dispatch_session_info(session_info))
    }

    pub fn kill_session(&mut self) -> OperationInfo {
        self.session = None;
        OperationInfo {
            session_info: SessionInfo::NotInitialized,
            available_commands: vec![OperationCommandCandidate::InitDispatchSessionLatest],
        }
    }

    pub async fn apply_dispatch_command(
        &mut self,
        command: DispatchCommand,
    ) -> Result<OperationInfo, EngineError> {
        let session = self.session_mut()?;
        let disp_core = session.dispatch_core_mut()?;

        match command {
            DispatchCommand::Start { now } => {
                let (view, req) = disp_core.start(now)?;
                let req = core_persistence_request_into_io(req);
                self.store.apply_persistence_request(req).await?;
                let session_info = dispatch_session_info_from_core(view);
                Ok(operation_info_with_dispatch_session_info(session_info))
            }
            DispatchCommand::Next { now } => {
                let (view, req) = disp_core.next(now)?;
                let req = core_persistence_request_into_io(req);
                self.store.apply_persistence_request(req).await?;
                let session_info = dispatch_session_info_from_core(view);
                Ok(operation_info_with_dispatch_session_info(session_info))
            }
            DispatchCommand::CompleteTask { task_id, now } => {
                let (view, req) = disp_core.complete_task(TaskId::new(task_id), now)?;
                let req = core_persistence_request_into_io(req);
                self.store.apply_persistence_request(req).await?;
                let session_info = dispatch_session_info_from_core(view);
                Ok(operation_info_with_dispatch_session_info(session_info))
            }
            DispatchCommand::TemporarilyClose => {
                let session = self.close_session()?;
                let disp_core = session.into_dispatch_core()?;
                let req = disp_core.close();
                let req = core_persistence_request_into_io(req);
                self.store.apply_persistence_request(req).await?;

                Ok(OperationInfo {
                    session_info: SessionInfo::NotInitialized,
                    available_commands: vec![OperationCommandCandidate::InitDispatchSessionLatest],
                })
            }
            DispatchCommand::Terminate => {
                let session = self.close_session()?;
                let disp_core = session.into_dispatch_core()?;
                let schedule_key = disp_core.schedule_key();
                let req = disp_core.close();
                let req = core_persistence_request_into_io(req);
                self.store.apply_persistence_request(req).await?;
                self.store.archive_instance_schedule(schedule_key).await?;

                Ok(OperationInfo {
                    session_info: SessionInfo::NotInitialized,
                    available_commands: vec![OperationCommandCandidate::InitDispatchSessionLatest],
                })
            }
        }
    }

    pub fn get_operation_info(&self) -> Result<OperationInfo, EngineError> {
        let Some(session) = self.session.as_ref() else {
            return Ok(OperationInfo {
                session_info: SessionInfo::NotInitialized,
                available_commands: vec![OperationCommandCandidate::InitDispatchSessionLatest],
            });
        };

        let session_info = match session {
            Session::Dispatch(core) => {
                let view = core.view()?;
                dispatch_session_info_from_core(view)
            }
            _ => unimplemented!(),
        };
        Ok(operation_info_with_dispatch_session_info(session_info))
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
