use todorailway_engine;
use todorailway_io::{self, tentative::TentativeStore};

#[test]
fn test_dispatch_flow() {
    let mut engine = todorailway_engine::TodorailwayEngine::new(Box::new(TentativeStore::new()));
}
