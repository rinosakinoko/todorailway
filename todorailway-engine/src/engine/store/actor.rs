use std::collections::HashMap;

use todorailway_io::TodorailwayStore;

use crate::engine::store::message::{StoreJobId, StoreResponse};

pub(crate) struct StoreActor {
    io: Box<dyn TodorailwayStore>,
    finished: HashMap<StoreJobId, StoreResponse>,
}
