use todorailway_core::{dispatch_session::CoreDispatchSession, models::RawSchedule};
use tokio::sync::oneshot;

pub(crate) enum Session {
    Dispatch(DispatchHandler),
    Edit {},
}

impl Session {
    fn new_dispatch(schedule: RawSchedule) -> Self {
        let (tx, rx) = oneshot::channel();
        let handler = DispatchHandler::new(tx);
        let actor = DispatchActor::new(CoreDispatchSession::new(schedule), rx);
        Session::Dispatch(handler)
    }
}

struct DispatchHandler {
    tx: oneshot::Sender<()>,
}
impl DispatchHandler {
    fn new(tx: oneshot::Sender<()>) -> Self {
        Self { tx }
    }
}

struct DispatchActor {
    core: CoreDispatchSession,
    rx: oneshot::Receiver<()>,
}

impl DispatchActor {
    fn new(core: CoreDispatchSession, rx: oneshot::Receiver<()>) -> Self {
        Self { core, rx }
    }
}

pub trait Runtime {
    fn spawn<F>(&self, future: F)
    where
        F: Future<Output = ()> + Send + 'static;
}

impl Engine {
    // 起動時にRuntimeの実装を渡す
    pub fn start<R: Runtime>(rt: R) -> EngineHandle {
        let (handle, mut engine) = Self::new();
        rt.spawn(async move {
            engine.run_loop().await;
        });
        handle
    }
}
