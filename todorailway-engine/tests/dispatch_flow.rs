use todorailway_engine::TodorailwayEngine;
use todorailway_io::{self, tentative::TentativeStore};

#[test]
fn test_dispatch_flow() {
    let _engine = TodorailwayEngine::new(Box::new(TentativeStore::new()));
}
