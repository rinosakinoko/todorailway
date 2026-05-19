use std::sync::Arc;

use crate::{
    DispatchSession, EngineError, SessionGenerator, engine::session::Session,
    logic::disp_session_info::dispatch_session_info_from_core,
};
use chrono::{DateTime, Utc};
use todorailway_contracts::{DispatchCommand, DispatchSessionInfo};
use todorailway_io::{DispatchSessionInitData, TodorailwayStore};
use todorailway_types::TaskId;

pub struct TodorailwayEngine {
    session: Option<Session>,
    session_generator: Arc<dyn SessionGenerator + Send + Sync>,
    store: Arc<dyn TodorailwayStore + Send + Sync>,
}

impl TodorailwayEngine {
    pub fn new(
        store: Arc<dyn TodorailwayStore + Send + Sync>,
        session_generator: Arc<dyn SessionGenerator + Send + Sync>,
    ) -> Self {
        Self {
            session: None,
            session_generator,
            store,
        }
    }

    pub async fn init_dispatch_session_latest(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(), EngineError> {
        if self.session.is_some() {
            tracing::error!("セッションはすでに初期化されています。");
            return Err(EngineError::InvalidSession {
                details: "セッションはすでに初期化されています。".to_string(),
            });
        }

        let init_data = self.store.load_dispatch_session_init_latest(now).await?;

        let session = match init_data {
            // todo: これは仮実装
            DispatchSessionInitData::NoSchedule => {
                tracing::info!("スケジュールが見つかりませんでした。");
                return Err(EngineError::Internal {
                    details: "スケジュールが見つかりませんでした。".to_string(),
                });
            }
            DispatchSessionInitData::ScheduleWithoutRestoration(schedule) => {
                tracing::info!("最新のスケジュールを読み込んでDispatchセッションを開始します。");
                Session::Dispatch(self.session_generator.new_dispatch(schedule)?)
            }
            DispatchSessionInitData::Restorable(triplet) => {
                tracing::info!("復元用トリプレットを読み込んでDispatchセッションを開始します。");
                // todo: 復元の整合性が取れないときは、警告を返すとともに、rawscheduleから新規セッションを開始するようにする。
                Session::Dispatch(self.session_generator.restore_dispatch(triplet)?)
            }
        };

        self.session = Some(session);
        Ok(())
    }

    pub fn engine_dispatch_handler(&self) -> Result<EngineDispatchHandler, EngineError> {
        let session = match &self.session {
            Some(session) => session.dispatch()?,
            None => {
                tracing::error!("セッションが初期化されていません。");
                return Err(EngineError::InvalidSession {
                    details: "セッションが初期化されていません。".to_string(),
                });
            }
        };

        let store = self.store.clone(); // Arcをクローンして渡す。lock中にawaitすることを防いでいる。

        Ok(EngineDispatchHandler::new(session, store))
    }
}

// Engineのロック外で使えるハンドラ
pub struct EngineDispatchHandler {
    dispatch: Arc<dyn DispatchSession + Send + Sync>,
    store: Arc<dyn TodorailwayStore + Send + Sync>,
}

impl EngineDispatchHandler {
    pub(crate) fn new(
        dispatch: Arc<dyn DispatchSession + Send + Sync>,
        store: Arc<dyn TodorailwayStore + Send + Sync>,
    ) -> Self {
        Self { dispatch, store }
    }

    pub async fn apply_dispatch_command(
        &self,
        command: DispatchCommand,
    ) -> Result<DispatchSessionInfo, EngineError> {
        match command {
            DispatchCommand::Start { now } => {
                let (view, req) = self.dispatch.start(now).await?;
                self.store.apply_persistence_request(req).await?;
                let info = dispatch_session_info_from_core(view);
                Ok(info)
            }
            DispatchCommand::Next { now } => {
                let (view, req) = self.dispatch.next(now).await?;
                self.store.apply_persistence_request(req).await?;
                let info = dispatch_session_info_from_core(view);
                Ok(info)
            }
            DispatchCommand::CompleteTask { now, task_id } => {
                let (view, req) = self
                    .dispatch
                    .complete_task(TaskId::new(task_id), now)
                    .await?;
                self.store.apply_persistence_request(req).await?;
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
