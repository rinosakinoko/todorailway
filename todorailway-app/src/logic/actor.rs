use todorailway_io::TodorailwayStore;
use tokio::sync::mpsc;

use crate::{
    actor::{actor::AppActor, actor_supporter::AppActorHandle},
    app::TodorailwayApp,
};

/// actorは適宣tokio::spawnなどでループさせよう。
pub fn setup_actor(store: impl TodorailwayStore + 'static) -> (AppActor, AppActorHandle) {
    let (tx, rx) = mpsc::channel(32);
    let app = TodorailwayApp::new(store);
    let handle = AppActorHandle::new(tx.clone());
    let actor = AppActor::new(app, tx, rx);
    (actor, handle)
}
