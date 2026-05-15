use std::collections::HashMap;

use todorailway_io::TodorailwayStore;
use tokio::sync::mpsc;

use crate::engine::store::message::{
    LoadType, RequestCategory, StoreJobId, StoreRequest, StoreResponse,
};

pub(crate) struct StoreActor {
    io: Box<dyn TodorailwayStore>,
    finished: HashMap<StoreJobId, StoreResponse>,
}

impl StoreActor {
    pub(crate) fn new(io: Box<dyn TodorailwayStore>) -> Self {
        Self {
            io,
            finished: HashMap::new(),
        }
    }
    pub(crate) async fn run_loop(&mut self, mut rx: mpsc::Receiver<StoreRequest>) {
        tracing::info!("StoreActor: run_loopを開始します。");
        while let Some(request) = rx.recv().await {
            match request.request_category {
                RequestCategory::Load(load_type) => match load_type {
                    LoadType::InstanceScheduleFromKey { schedule_id } => {}
                    LoadType::InstanceScheduleFromNow { now } => {
                        let schedule = self.io.load_instance_schedule_latest(now).await;
                    }
                },
                RequestCategory::Save(save_type) => {
                    // Handle save requests
                }
            }
        }
        tracing::info!("StoreActor: rx.recv()がNoneを返したので、ループを終了します。");
    }
}
