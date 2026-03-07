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
use todorailway_contracts::RawSchedule;
use uuid::Uuid;

use crate::error::IoError;
pub mod error;
/// トレイトだけ定義しておく
#[async_trait]
pub trait TodorailwayStore: Send + Sync {
    async fn save_snapshot_latest(&self, snapshot_json: String) -> Result<(), IoError>;
    async fn load_snapshot_latest(&self) -> Result<RawSchedule, IoError>;
    async fn save_schedule(&self, schedule_id: Uuid, schedule: RawSchedule) -> Result<(), IoError>;
    async fn load_schedule(&self, schedule_id: Uuid) -> Result<RawSchedule, IoError>;

    async fn load_schedule_latest(&self, now: DateTime<Utc>) -> Result<RawSchedule, IoError>;
}
