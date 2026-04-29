use todorailway_contracts::PendingTaskCompletionStatus;
use todorailway_io::TodorailwayStore;
use tokio::sync::mpsc;

use crate::app_actor::{actor::AppActor, app::TodorailwayApp, supporter::AppActorHandle};

/// actorは適宣tokio::spawnなどでループさせよう。
pub fn setup_actor<T, U>(store: T, io_job_completion_notification: U) -> (AppActor, AppActorHandle)
where
    T: TodorailwayStore + 'static,
    U: Fn(PendingTaskCompletionStatus) + Send + Sync + 'static,
{
    let (tx, rx) = mpsc::channel(32);

    let app = TodorailwayApp::new(store);

    let handle = AppActorHandle::new(tx.clone());

    let actor = AppActor::new(app, tx, rx, io_job_completion_notification);

    (actor, handle)
}
