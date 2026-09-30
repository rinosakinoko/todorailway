use todorailway_io::test_todorailway_store;

use crate::engine::{setup_store, StoreCfg};

test_todorailway_store!(setup: (|| setup_store(StoreCfg::InMemory, false).unwrap().0));
