use crate::{
    EngineError,
    engine::{session::Session, store::Store},
};
use chrono::{DateTime, Utc};
use todorailway_io::{DispatchSessionInitData, TodorailwayStore};

mod session;
mod store;

pub struct TodorailwayEngine {
    session: Option<Session>,
    store: Store,
}

impl TodorailwayEngine {
    pub fn new(io: Box<dyn TodorailwayStore>, runtime: impl Runtime) -> Self {
        Self {
            session: None,
            store: Store::new(io, runtime),
        }
    }

    pub async fn init_dispatch_session_latest(
        &mut self,
        runtime: impl Runtime,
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
                Session::new_dispatch(schedule, runtime)?
            }
            DispatchSessionInitData::Restorable(triplet) => {
                tracing::info!("復元用トリプレットを読み込んでDispatchセッションを開始します。");
                // todo: 復元の整合性が取れないときは、警告を返すとともに、rawscheduleから新規セッションを開始するようにする。
                Session::restore_dispatch(triplet, runtime)?
            }
        };

        self.session = Some(session);
        Ok(())
    }
}

pub trait Runtime {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static);
}
