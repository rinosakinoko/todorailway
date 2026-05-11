//! todorailway-io
//! 永続化の抽象化を担う
//!
//! - 何を持つ？
//!   - trait Storage { save/load } などのインターフェース
//!   - 保存形式のDTO（Snapshot構造体）など
//! - 何を持たない？
//!   - 実装の詳細
//!   - ファイル実装、DB実装、HTTP実装

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use todorailway_contracts::{ApiError, DispatcherInfo};
use uuid::Uuid;

use crate::db_raw::{DbRawSchedule, DbRawTrainPath};

pub mod db_raw;
/// トレイトだけ定義しておく
#[async_trait]
pub trait TodorailwayStore: Send + Sync {
    async fn save_snapshot_latest(
        &self,
        schedule_id: Uuid,
        dispatcher_info: DispatcherInfo,
    ) -> Result<(), ApiError>;
    async fn load_snapshot_latest(&self, schedule_id: Uuid) -> Result<DispatcherInfo, ApiError>;
    async fn delete_snapshot_history(&self, schedule_id: Uuid) -> Result<(), ApiError>;

    async fn save_instance_schedule(&self, schedule: DbRawSchedule) -> Result<(), ApiError>;
    async fn load_instance_schedule(
        &self,
        id: Uuid,
    ) -> Result<(DbRawSchedule, Option<DispatcherInfo>), ApiError>;

    async fn load_instance_schedule_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<(DbRawSchedule, Option<DispatcherInfo>), ApiError>;

    async fn save_master_schedule(&self, schedule: DbRawSchedule) -> Result<(), ApiError>;
    async fn load_master_schedule(&self, id: Uuid) -> Result<DbRawSchedule, ApiError>;
    async fn save_master_train_path(&self, train_path: DbRawTrainPath) -> Result<(), ApiError>;
    async fn load_master_train_path(&self, id: Uuid) -> Result<DbRawTrainPath, ApiError>;
}
