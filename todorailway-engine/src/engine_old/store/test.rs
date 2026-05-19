use std::{pin::Pin, sync::Arc};

use async_trait::async_trait;
use chrono::{DateTime, TimeZone, Utc};
use todorailway_core::dispatch_session::dto::PersistenceRequest;
use todorailway_io::{DispatchSessionInitData, IoError, TodorailwayStore};

use crate::engine_old::{RuntimeSpawner, store::Store};

fn base_time() -> chrono::DateTime<chrono::Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

#[derive(Clone)]
struct TestRuntime;
impl RuntimeSpawner for TestRuntime {
    fn spawn(&self, future: impl Future<Output = ()> + Send + 'static) {
        tokio::spawn(future);
    }
}

struct TestStore;
#[async_trait]
impl TodorailwayStore for TestStore {
    async fn apply_persistence_request(&self, _request: PersistenceRequest) -> Result<(), IoError> {
        Ok(())
    }

    async fn load_dispatch_session_init_latest(
        &self,
        _now: DateTime<Utc>,
    ) -> Result<DispatchSessionInitData, IoError> {
        Ok(DispatchSessionInitData::NoSchedule)
    }
}

#[tokio::test]
async fn test_store_creation() {
    let runtime = TestRuntime;
    let io = TestStore;
    let Store(handler) = Store::new(Box::new(io), runtime);
    let result = handler.load_dispatch_session_init_latest(Utc::now()).await;

    assert!(result.is_ok())
}
