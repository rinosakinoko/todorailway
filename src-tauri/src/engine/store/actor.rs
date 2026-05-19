use rusqlite::Connection;
use todorailway_io::IoError;
use tokio::sync::mpsc;

use crate::engine::store::{message::StoreRequest, AppDirInfo};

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
                    continue;
                }
                StoreRequest::ApplyPersistenceRequest {
                    persistence_request,
                    res_tx,
                } => {
                    continue;
                }
            };
        }
        tracing::info!("StoreActor: rx.recv()がNoneを返したので、ループを終了します。");
    }

    fn get_connection(&self) -> Result<Connection, IoError> {
        let conn = Connection::open(&self.dir_info.app_dir_path.join(&self.dir_info.db_file_name))
            .map_err(|e| IoError::Internal {
                details: format!("SQL connection failed: {e}"),
            })?;
        Ok(conn)
    }
}
