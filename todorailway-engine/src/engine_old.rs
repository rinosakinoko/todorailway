use std::sync::Arc;

use crate::{
    EngineError,
    engine_old::{session::Session, store::Store},
    logic::disp_session_info::dispatch_session_info_from_core,
};
use chrono::{DateTime, Utc};
use todorailway_contracts::{DispatchCommand, DispatchSessionInfo};
use todorailway_io::{DispatchSessionInitData, TodorailwayStore};
use todorailway_types::TaskId;

mod session;
mod store;

pub struct TodorailwayEngine<R: RuntimeSpawner> {
    session: Option<Session>,
    store: Store,
    runtime: R,
}

impl<R: RuntimeSpawner> TodorailwayEngine<R> {
    pub fn new(io: Box<dyn TodorailwayStore>, runtime: R) -> Self {
        Self {
            session: None,
            store: Store::new(io, runtime.clone()),
            runtime,
        }
    }

    pub async fn init_dispatch_session_latest(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(), EngineError> {
        let init_data = self
            .store
            .handler()
            .load_dispatch_session_init_latest(Utc::now())
            .await?;

        let session = match init_data {
            // todo: これは仮実装
            DispatchSessionInitData::NoSchedule => {
                tracing::info!("スケジュールが見つかりませんでした。");
                return Err(EngineError::Internal {
                    details: "".to_string(),
                });
            }
            DispatchSessionInitData::ScheduleWithoutRestoration(schedule) => {
                tracing::info!("最新のスケジュールを読み込んでDispatchセッションを開始します。");
                Session::new_dispatch(schedule, self.runtime.clone())?
            }
            DispatchSessionInitData::Restorable(triplet) => {
                tracing::info!("復元用トリプレットを読み込んでDispatchセッションを開始します。");
                // todo: 復元の整合性が取れないときは、警告を返すとともに、rawscheduleから新規セッションを開始するようにする。
                Session::restore_dispatch(triplet, self.runtime.clone())?
            }
        };

        self.session = Some(session);
        Ok(())
    }

    pub async fn apply_dispatch_command(
        &mut self,
        command: DispatchCommand,
    ) -> Result<DispatchSessionInfo, EngineError> {
        let handler = match &self.session {
            Some(Session::Dispatch(handler)) => handler,
            Some(_) => {
                tracing::error!("現在のセッションはDispatchセッションではありません。");
                return Err(EngineError::InvalidSession);
            }
            None => {
                tracing::error!("セッションが初期化されていません。");
                return Err(EngineError::InvalidSession);
            }
        };

        match command {
            DispatchCommand::InitFromNow { now } => {
                let schedule = self
                    .store
                    .handler()
                    .load_dispatch_session_init_latest(now)
                    .await?;
                unimplemented!()
            }
            DispatchCommand::Start { now } => {
                let (view, req) = handler.start(now).await??;
                self.store.handler().apply_persistence_request(req).await?;
                let info = dispatch_session_info_from_core(view);
                Ok(info)
            }
            DispatchCommand::Next { now } => {
                let (view, req) = handler.next(now).await??;
                self.store.handler().apply_persistence_request(req).await?;
                let info = dispatch_session_info_from_core(view);
                Ok(info)
            }
            DispatchCommand::CompleteTask { now, task_id } => {
                let (view, req) = handler.complete_task(now, TaskId::new(task_id)).await??;
                self.store.handler().apply_persistence_request(req).await?;
                let info = dispatch_session_info_from_core(view);
                Ok(info)
            }
            DispatchCommand::TemporarilyClose => {
                unimplemented!()
            }
            DispatchCommand::Terminate { now } => {
                unimplemented!()
            }
        }
    }
}

pub trait RuntimeSpawner: Clone + 'static {
    fn spawn(&self, fut: impl Future<Output = ()> + Send + 'static);
}
