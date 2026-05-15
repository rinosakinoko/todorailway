use tokio::sync::mpsc;

use crate::engine::store::message::{StoreJobId, StoreRequest, StoreResponse};

pub struct StoreHandler {
    tx: mpsc::Sender<StoreRequest>,
    finished_notif: Option<Box<dyn Fn(StoreJobId, StoreResponse)>>,
}

impl StoreHandler {
    pub(crate) fn new(
        tx: mpsc::Sender<StoreRequest>,
        finished_notif: Option<Box<dyn Fn(StoreJobId, StoreResponse)>>,
    ) -> Self {
        Self { tx, finished_notif }
    }
}
