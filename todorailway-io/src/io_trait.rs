use async_trait::async_trait;
use chrono::{DateTime, Utc};
use todorailway_contracts::{ApiError, DispatcherView};

use crate::DbSchedule;

/// トレイトだけ定義しておく
#[async_trait]
pub trait TodorailwayStore: Send + Sync {
    // async fn save_snapshot_latest(
    //     &self,
    //     schedule_id: Uuid,
    //     dispatcher_info: DispatcherView,
    // ) -> Result<(), ApiError>;
    // async fn load_snapshot_latest(&self, schedule_id: Uuid) -> Result<DispatcherView, ApiError>;
    // async fn delete_snapshot_history(&self, schedule_id: Uuid) -> Result<(), ApiError>;

    // async fn save_instance_schedule(&self, schedule: DbSchedule) -> Result<(), ApiError>;
    // async fn load_instance_schedule(
    //     &self,
    //     id: Uuid,
    // ) -> Result<(DbSchedule, Option<DispatcherView>), ApiError>;

    async fn load_instance_schedule_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<(DbSchedule, Option<DispatcherView>), ApiError>;

    // async fn save_master_schedule(&self, schedule: DbSchedule) -> Result<(), ApiError>;
    // async fn load_master_schedule(&self, id: Uuid) -> Result<DbSchedule, ApiError>;
    // async fn save_master_train_path(&self, train_path: DbTrainPath) -> Result<(), ApiError>;
    // async fn load_master_train_path(&self, id: Uuid) -> Result<DbTrainPath, ApiError>;
}
