use std::{path::PathBuf, time::Duration};

use chrono::{DateTime, Utc};
use todorailway_contracts::{ApiError, RawSchedule};
use todorailway_io::TodorailwayStore;
use todorailway_mock::mocks::mock_1::mock_1;
use tokio::time::{sleep, Sleep};
use uuid::Uuid;

pub struct TauriStore {
    app_dir_path: PathBuf,
}

impl TauriStore {
    pub fn new(app_dir_path: PathBuf) -> Self {
        Self { app_dir_path }
    }
}
#[async_trait::async_trait]
impl TodorailwayStore for TauriStore {
    async fn save_snapshot_latest(&self, snapshot_json: String) -> Result<(), ApiError> {
        todo!()
    }

    async fn load_snapshot_latest(&self) -> Result<RawSchedule, ApiError> {
        todo!()
    }

    async fn save_schedule(
        &self,
        schedule_id: Uuid,
        schedule: RawSchedule,
    ) -> Result<(), ApiError> {
        todo!()
    }

    async fn load_schedule(&self, schedule_id: Uuid) -> Result<RawSchedule, ApiError> {
        todo!()
    }

    async fn load_schedule_latest(&self, now: DateTime<Utc>) -> Result<RawSchedule, ApiError> {
        let _ = now;
        let _ = sleep(Duration::from_millis(300)).await;
        Ok(mock_1())
    }
}
