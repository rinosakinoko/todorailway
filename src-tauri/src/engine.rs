use std::sync::Arc;

use todorailway_engine::TodorailwayEngine;

use crate::engine::{session::TauriSessionGenerator, store::setup_store};

mod session;
mod store;

pub(crate) use store::AppDirInfo;

pub(crate) fn setup_engine(dir_info: AppDirInfo) -> TodorailwayEngine {
    let session_generator = Arc::new(TauriSessionGenerator);
    let store = Arc::new(setup_store(dir_info));
    TodorailwayEngine::new(store, session_generator)
}
