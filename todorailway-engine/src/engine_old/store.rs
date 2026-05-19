use todorailway_io::TodorailwayStore;

use crate::{
    RuntimeSpawner,
    engine_old::store::{actor::StoreActor, handler::StoreHandler},
};

mod actor;
mod handler;
mod message;

pub(crate) struct Store(StoreHandler);
impl Store {
    pub(crate) fn new(io: Box<dyn TodorailwayStore>, runtime: impl RuntimeSpawner) -> Self {
        let (tx, rx) = tokio::sync::mpsc::channel(5);

        let handler = StoreHandler::new(tx);

        let mut actor = StoreActor::new(io);
        runtime.spawn(Box::pin(async move { actor.run_loop(rx).await }));

        Self(handler)
    }

    pub(crate) fn handler(&self) -> &StoreHandler {
        &self.0
    }
}

#[cfg(test)]
mod test;
