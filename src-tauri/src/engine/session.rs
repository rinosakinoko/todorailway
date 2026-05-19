use tauri::async_runtime;
use todorailway_core::{
    dispatch_session::{CoreDispatchSession, RestoreTriplet},
    models::RawSchedule,
};
use todorailway_engine::{DispatchSession, EditSession, EngineError, SessionGenerator};
use tokio::sync::mpsc;

use crate::engine::session::dispatch::{DispatchActor, DispatchHandler};

mod dispatch;
mod edit;

pub(crate) struct TauriSessionGenerator;
impl SessionGenerator for TauriSessionGenerator {
    fn new_dispatch(&self, schedule: RawSchedule) -> Result<Box<dyn DispatchSession>, EngineError> {
        let (tx, rx) = mpsc::channel(32);

        let handler = DispatchHandler::new(tx);

        let mut actor = DispatchActor::new(CoreDispatchSession::new(schedule)?, rx);

        async_runtime::spawn(async move {
            actor.run_loop().await;
        });

        Ok(Box::new(handler))
    }

    fn restore_dispatch(
        &self,
        triplet: RestoreTriplet,
    ) -> Result<Box<dyn DispatchSession>, EngineError> {
        let (tx, rx) = mpsc::channel(32);

        let handler = DispatchHandler::new(tx);

        let mut actor = DispatchActor::new(CoreDispatchSession::restore(triplet)?, rx);

        async_runtime::spawn(async move {
            actor.run_loop().await;
        });

        Ok(Box::new(handler))
    }

    fn new_edit(&self) -> Result<Box<dyn EditSession>, EngineError> {
        unimplemented!()
    }
}
