use todorailway_io::TodorailwayStore;

use crate::engine::store::{actor::StoreActor, handler::StoreHandler};

mod actor;
mod handler;
mod message;

pub(crate) struct Store(StoreHandler);
impl Store {
    pub(crate) fn new(io: Box<dyn TodorailwayStore>) -> Self {
        let (tx, rx) = tokio::sync::mpsc::channel(100);

        let handler = StoreHandler::new(tx, None);

        let mut actor = StoreActor::new(io);
        tokio::spawn(async move { actor.run_loop(rx).await });

        Self(handler)
    }
}
