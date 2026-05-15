use todorailway_core::{
    dispatch_session::{CoreDispatchSession, RestoreTriplet},
    models::RawSchedule,
};
use tokio::sync::mpsc;

use crate::{
    engine::{
        Runtime,
        session::dispatch::{DispatchActor, DispatchHandler},
    },
    error::EngineError,
};
mod dispatch;

pub(super) enum Session {
    Dispatch(DispatchHandler),
    Edit {},
}

impl Session {
    pub(crate) fn new_dispatch(
        schedule: RawSchedule,
        runtime: impl Runtime,
    ) -> Result<Self, EngineError> {
        // todo: bufferはとりあえず100。必要に応じて調整する。
        let (tx, rx) = mpsc::channel(100);

        let handler = DispatchHandler::new(tx);

        let mut actor = DispatchActor::new(CoreDispatchSession::new(schedule)?, rx);
        runtime.spawn(async move {
            actor.run_loop().await;
        });

        Ok(Session::Dispatch(handler))
    }

    pub(crate) fn restore_dispatch(
        triplet: RestoreTriplet,
        runtime: impl Runtime,
    ) -> Result<Self, EngineError> {
        // todo: bufferはとりあえず100。必要に応じて調整する。
        let (tx, rx) = mpsc::channel(100);

        let handler = DispatchHandler::new(tx);

        let mut actor = DispatchActor::new(CoreDispatchSession::restore(triplet)?, rx);
        runtime.spawn(async move {
            actor.run_loop().await;
        });

        Ok(Session::Dispatch(handler))
    }
}

#[cfg(test)]
mod test;
