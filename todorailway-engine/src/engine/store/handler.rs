use uuid::Uuid;

use crate::engine::store::message::{StoreJobId, StoreRequest, StoreResponse};

pub struct StoreHandler {
    tx: tokio::sync::mpsc::Sender<StoreRequest>,
    finished_notif: Option<Box<dyn Fn(StoreJobId, StoreResponse)>>,
}
