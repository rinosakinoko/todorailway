use todorailway_core::{
    dispatch_session::{CoreDispatchSession, RestoreTriplet},
    models::RawSchedule,
};
use tokio::sync::mpsc;

use crate::{
    EngineError,
    engine_old::{
        RuntimeSpawner,
        session::dispatch::{actor::DispatchActor, handler::DispatchHandler},
    },
};
mod dispatch;

pub(super) enum Session {
    Dispatch(DispatchHandler),
    Edit(),
}

impl Session {
    pub(crate) fn new_dispatch(
        schedule: RawSchedule,
        runtime: impl RuntimeSpawner,
    ) -> Result<Self, EngineError> {
        // todo: bufferはとりあえず3。必要に応じて調整する。
        let (tx, rx) = mpsc::channel(3);

        let handler = DispatchHandler::new(tx);

        let mut actor = DispatchActor::new(CoreDispatchSession::new(schedule)?, rx);
        runtime.spawn(async move {
            actor.run_loop().await;
        });

        Ok(Session::Dispatch(handler))
    }

    pub(crate) fn restore_dispatch(
        triplet: RestoreTriplet,
        runtime: impl RuntimeSpawner,
    ) -> Result<Self, EngineError> {
        let (tx, rx) = mpsc::channel(3);

        let handler = DispatchHandler::new(tx);

        let mut actor = DispatchActor::new(CoreDispatchSession::restore(triplet)?, rx);
        runtime.spawn(async move {
            actor.run_loop().await;
        });

        Ok(Session::Dispatch(handler))
    }

    pub(crate) fn dispatch_handler(&self) -> Result<&DispatchHandler, EngineError> {
        match self {
            Session::Dispatch(handler) => Ok(handler),
            _ => Err(EngineError::InvalidSession),
        }
    }
}

#[cfg(test)]
mod test;
