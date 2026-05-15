use std::collections::HashMap;

use todorailway_io::TodorailwayStore;
use uuid::Uuid;

pub(crate) struct Store {
    io: Box<dyn TodorailwayStore>,
    finished_notif: Box<dyn Fn(Uuid, String)>,
    finished_io: HashMap<Uuid, String>,
}
