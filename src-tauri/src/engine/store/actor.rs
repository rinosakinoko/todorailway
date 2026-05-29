use chrono::Utc;
use rusqlite::Connection;
use todorailway_io::IoError;
use tokio::sync::mpsc;

use crate::engine::store::{
    actor::{
        apply_persistence_request::apply_persistence_request,
        archive_instance_schedule::archive_instance_schedule,
        load_dispatch_session_init_latest::load_dispatch_session_init_latest,
        save_instance_schedule::save_instance_schedule,
    },
    message::StoreRequest,
    AppDirInfo,
};
mod apply_persistence_request;
mod archive_instance_schedule;
mod load_dispatch_session_init_latest;
mod save_instance_schedule;

pub(crate) struct StoreActor {
    dir_info: AppDirInfo,
}

impl StoreActor {
    pub(crate) fn new(dir_info: AppDirInfo) -> Self {
        Self { dir_info }
    }

    pub(crate) async fn run_loop(&mut self, mut rx: mpsc::Receiver<StoreRequest>) {
        tracing::info!(event = "store.actor.started");
        while let Some(request) = rx.recv().await {
            match request {
                StoreRequest::LoadDispatchSessionInitLatest { now, res_tx } => {
                    let result = self.process_with_connection(|conn| {
                        load_dispatch_session_init_latest(conn, now)
                    });
                    let _ = res_tx.send(result);
                }
                StoreRequest::ApplyPersistenceRequest {
                    persistence_request,
                    res_tx,
                } => {
                    let result = self.process_with_connection(|conn| {
                        apply_persistence_request(conn, persistence_request, now_timestamp_millis())
                    });
                    let _ = res_tx.send(result);
                }
                StoreRequest::SaveInstanceSchedule { schedule, res_tx } => {
                    let result =
                        self.process_with_connection(|conn| save_instance_schedule(conn, schedule));
                    let _ = res_tx.send(result);
                }
                StoreRequest::ArchiveInstanceSchedule {
                    schedule_key,
                    res_tx,
                } => {
                    let result = self.process_with_connection(|conn| {
                        archive_instance_schedule(conn, schedule_key, now_timestamp_millis())
                    });
                    let _ = res_tx.send(result);
                }
            };
        }
        tracing::info!(event = "store.actor.ended", status = "success",);
    }

    // todo: 毎度connectionは重いので、なるべくactorのフィールドとして持っておいて、必要に応じてトランザクションを切る形に変更すべし。
    // たぶん連打したらカクつくと思われる。
    // ただmvpはこれで行く。
    fn process_with_connection<T>(
        &self,
        f: impl FnOnce(&mut Connection) -> Result<T, IoError>,
    ) -> Result<T, IoError> {
        let db_file_path = self.dir_info.app_dir_path.join(&self.dir_info.db_file_name);

        let mut conn = Connection::open(&db_file_path).map_err(|e| IoError::StoreAccess {
            details: format!("SQL connection failed: {e}"),
        })?;

        conn.execute("PRAGMA foreign_keys = ON;", [])
            .map_err(|e| IoError::Internal {
                details: format!("Failed to enable foreign keys: {e}"),
            })?;

        f(&mut conn)
    }
}

fn now_timestamp_millis() -> i64 {
    Utc::now().timestamp_millis()
}
