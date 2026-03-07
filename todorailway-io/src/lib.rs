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
pub mod error;
/// トレイトだけ定義しておく
#[async_trait]
pub trait SnapshotStore: Send + Sync {
    async fn save_latest(&self, snapshot_json: String) -> Result<(), String>;
    async fn load_latest(&self) -> Result<Option<String>, String>;
}

#[async_trait]
pub trait ScheduleStore: Send + Sync {
    async fn save_schedule(&self, schedule_id: &str, schedule_json: String) -> Result<(), String>;
    async fn load_schedule(&self, schedule_id: &str) -> Result<Option<String>, String>;

    async fn load_latest_schedule(
        &self,
        now: DateTime<Utc>,
    ) -> Result<Option<(String, String)>, String>;
}
