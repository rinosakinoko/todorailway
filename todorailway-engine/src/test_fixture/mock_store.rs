use todorailway_io::{TodorailwayStore, test_todorailway_store};

pub struct MockStore;
impl TodorailwayStore for MockStore {}

test_todorailway_store!(setup: || MockStore);
