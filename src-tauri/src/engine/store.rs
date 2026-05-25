use std::path::PathBuf;

use rusqlite::Connection;
use rusqlite_migration::{Migrations, M};
use tauri::async_runtime::{self, JoinHandle};

use tokio::sync::mpsc;

use crate::{
    engine::store::{actor::StoreActor, fixture::seed_dev_data, handler::StoreHandler},
    error::TauriError,
};

mod actor;
mod db_models;
mod handler;
mod message;

#[cfg(feature = "dev_fixtures")]
mod fixture;

pub(crate) struct AppDirInfo {
    pub app_dir_path: PathBuf,
    pub db_file_name: String,
}

pub(crate) fn setup_store(
    dir_info: AppDirInfo,
) -> Result<(StoreHandler, JoinHandle<()>), TauriError> {
    migrate_database(&dir_info.app_dir_path.join(&dir_info.db_file_name))?;

    let (tx, rx) = mpsc::channel(32);
    let handler = StoreHandler::new(tx);

    let mut actor = StoreActor::new(dir_info);

    let join_handle = async_runtime::spawn(async move {
        actor.run_loop(rx).await;
    });

    if should_seed_dev_data() {
        seed_dev_data(handler.clone());
    }

    Ok((handler, join_handle))
}

fn migrate_database(db_file_path: &PathBuf) -> Result<(), TauriError> {
    let migrations = Migrations::new(vec![
        M::up(include_str!(
            "./store/sql/instance_schedule/migration_v0.sql"
        )),
        M::up(include_str!("./store/sql/actual_data/migration_v0.sql")),
        M::up(include_str!("./store/sql/snapshot/migration_v0.sql")),
    ]);

    let mut conn = Connection::open(db_file_path).map_err(|e| TauriError::Setup {
        details: e.to_string(),
    })?;

    conn.execute("PRAGMA foreign_keys = ON;", [])
        .map_err(|e| TauriError::Setup {
            details: e.to_string(),
        })?;

    migrations
        .to_latest(&mut conn)
        .map_err(|e| TauriError::Setup {
            details: e.to_string(),
        })?;

    Ok(())
}

fn should_seed_dev_data() -> bool {
    cfg!(debug_assertions)
        && cfg!(feature = "dev_fixtures")
        && std::env::var("TODORAILWAY_SEED").as_deref() == Ok("1")
}
