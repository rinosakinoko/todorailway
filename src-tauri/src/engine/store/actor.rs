use rusqlite::Connection;
use todorailway_io::IoError;
use tokio::sync::mpsc;

use crate::engine::store::{
    actor::load_dispatch_session_init_latest::load_dispatch_session_init_latest,
    message::StoreRequest, AppDirInfo,
};
mod load_dispatch_session_init_latest;

pub(crate) struct StoreActor {
    dir_info: AppDirInfo,
}

impl StoreActor {
    pub(crate) fn new(dir_info: AppDirInfo) -> Self {
        Self { dir_info }
    }

    pub(crate) async fn run_loop(&mut self, mut rx: mpsc::Receiver<StoreRequest>) {
        tracing::info!("StoreActor: run_loopを開始します。");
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
                        // Implement the persistence logic here
                        Ok(())
                    });
                    let _ = res_tx.send(result);
                }
            };
        }
        tracing::info!("StoreActor: rx.recv()がNoneを返したので、ループを終了します。");
    }

    fn process_with_connection<T>(
        &self,
        f: impl FnOnce(&Connection) -> Result<T, IoError>,
    ) -> Result<T, IoError> {
        let db_file_path = self.dir_info.app_dir_path.join(&self.dir_info.db_file_name);

        let conn = Connection::open(&db_file_path).map_err(|e| IoError::StoreAccess {
            details: format!("SQL connection failed: {e}"),
        })?;

        f(&conn)
    }
}
