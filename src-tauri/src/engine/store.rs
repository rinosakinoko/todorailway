use std::path::PathBuf;

use tauri::async_runtime::{self, JoinHandle};

use todorailway_io::IoError;
use tokio::sync::mpsc;

use crate::{
    engine::store::{actor::StoreActor, fixture::seed_dev_data, handler::StoreHandler},
    error::BackendError,
};

mod actor;
mod db_models;
mod error;
mod handler;
mod message;

#[cfg(feature = "dev_fixtures")]
mod fixture;

pub(crate) enum StoreCfg {
    InMemory,
    OnDisk {
        app_dir_path: PathBuf,
        db_file_name: String,
    },
}

pub(crate) fn setup_store(
    cfg: StoreCfg,
    allow_seed_injection: bool,
) -> Result<(StoreHandler, JoinHandle<Result<(), IoError>>), BackendError> {
    let (tx, rx) = mpsc::channel(32);
    let handler = StoreHandler::new(tx);

    let mut actor = StoreActor;

    let join_handle = async_runtime::spawn(async move { actor.run_loop(cfg, rx).await });

    if allow_seed_injection && should_seed_dev_data() {
        seed_dev_data(handler.clone());
    }

    Ok((handler, join_handle))
}

fn should_seed_dev_data() -> bool {
    cfg!(debug_assertions)
        && cfg!(feature = "dev_fixtures")
        && std::env::var("TODORAILWAY_SEED").as_deref() == Ok("1")
}

#[cfg(test)]
mod test;
