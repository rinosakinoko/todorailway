use std::path::PathBuf;

use todorailway_contracts::DatabaseInitStatus;
use tokio::sync::watch;

use crate::database::init_database;

pub(crate) fn init_db(db_file_path: PathBuf, db_init_tx: watch::Sender<DatabaseInitStatus>) {
    tauri::async_runtime::spawn(async move {
        let db_init_result = init_database(db_file_path).await;
        match db_init_result {
            Ok(()) => {
                db_init_tx.send_replace(DatabaseInitStatus::Ready);
                tracing::info!("Database initialized successfully.");
            }
            Err(e) => {
                db_init_tx.send_replace(DatabaseInitStatus::Failed { error: e.clone() });
                tracing::error!("Failed to initialize database: {:?}", e);
            }
        };
    });
}

pub(crate) struct DbInitState {
    pub(crate) tx: watch::Sender<DatabaseInitStatus>,
    pub(crate) rx: watch::Receiver<DatabaseInitStatus>,
}

impl DbInitState {
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(DatabaseInitStatus::Initializing);
        Self { tx, rx }
    }
}
