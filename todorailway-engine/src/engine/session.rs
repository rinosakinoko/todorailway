use todorailway_contracts::ApiError;
use todorailway_core::{dispatch_session::CoreDispatchSession, models::RawSchedule};
use tokio::sync::oneshot;

use crate::{engine::Runtime, error::EngineError};

pub(super) enum Session {
    Dispatch(DispatchHandler),
    Edit {},
}

impl Session {
    fn new_dispatch(schedule: RawSchedule, runtime: impl Runtime) -> Result<Self, ApiError> {
        let (tx, rx) = oneshot::channel();
        let handler = DispatchHandler::new(tx);
        let mut actor = DispatchActor::new(
            CoreDispatchSession::new(schedule).map_err(EngineError::from)?,
            rx,
        );

        runtime.spawn(async move {
            actor.run_loop().await;
        });

        Ok(Session::Dispatch(handler))
    }
}

pub(super) struct DispatchHandler {
    tx: oneshot::Sender<()>,
}
impl DispatchHandler {
    fn new(tx: oneshot::Sender<()>) -> Self {
        Self { tx }
    }
}

pub(super) struct DispatchActor {
    core: CoreDispatchSession,
    rx: oneshot::Receiver<()>,
}

impl DispatchActor {
    fn new(core: CoreDispatchSession, rx: oneshot::Receiver<()>) -> Self {
        Self { core, rx }
    }
    fn run_loop(&mut self) -> impl std::future::Future<Output = ()> {
        async move {}
    }
}
