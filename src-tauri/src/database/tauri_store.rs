use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use std::path::PathBuf;
use todorailway_contracts::{ApiError, DispatcherInfo, RawSchedule, RawTrainPath};
use todorailway_io::TodorailwayStore;

use uuid::Uuid;

pub struct TauriStore {
    app_dir_path: PathBuf,
    db_file_name: String,
}

impl TauriStore {
    pub fn new(app_dir_path: PathBuf, db_file_name: impl Into<String>) -> Result<Self, ApiError> {
        Ok(Self {
            app_dir_path,
            db_file_name: db_file_name.into(),
        })
    }

    fn get_connection(&self) -> Result<Connection, ApiError> {
        let db_path = self.app_dir_path.join(&self.db_file_name);
        let conn = Connection::open(db_path).map_err(|e| ApiError::Io {
            message: "SQL connection fialed".to_string(),
            details: Some(e.to_string()),
        })?;
        Ok(conn)
    }
}

#[async_trait::async_trait]
impl TodorailwayStore for TauriStore {
    async fn save_snapshot_latest(
        &self,
        schedule_id: Uuid,
        dispatcher_info: DispatcherInfo,
    ) -> Result<(), ApiError> {
        let mut conn = self.get_connection()?;

        // BEGIN IMMEDIATE で競合防止
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| rusqlite_err_to_api_err(e, "Failed to start transaction"))?;

        let next_version: i64 = tx
            .query_row(
                r#"
                SELECT COALESCE(MAX(snapshot_version), 0) + 1
                FROM schedule_snapshot
                WHERE schedule_id = ?
                "#,
                [schedule_id.to_string()],
                |row| row.get(0),
            )
            .map_err(|e| rusqlite_err_to_api_err(e, "Failed to get next snapshot version"))?;

        let dispatcher_info_json =
            serde_json::to_string(&dispatcher_info).map_err(|e| ApiError::Io {
                message: "Failed to serialize dispatcher info".to_string(),
                details: Some(e.to_string()),
            })?;

        let snapshot_id = Uuid::new_v4();

        tx.execute(
            r#"
            INSERT INTO schedule_snapshot (id, schedule_id, dispatcher_info_json, snapshot_version)
            VALUES (?, ?, ?, ?)
            "#,
            params![
                snapshot_id.to_string(),
                schedule_id.to_string(),
                dispatcher_info_json,
                next_version
            ],
        )
        .map_err(|e| rusqlite_err_to_api_err(e, "Failed to save snapshot"))?;

        // snapshot保存後に最新スナップショットIDを更新
        tx.execute(
            r#"
        UPDATE instance_schedule
        SET latest_snapshot_id = ?
        WHERE id = ?
        "#,
            params![snapshot_id.to_string(), schedule_id.to_string()],
        )
        .map_err(|e| rusqlite_err_to_api_err(e, "Failed to update instance schedule"))?;

        tx.commit()
            .map_err(|e| rusqlite_err_to_api_err(e, "Failed to commit transaction"))?;
        Ok(())
    }

    async fn load_snapshot_latest(&self, schedule_id: Uuid) -> Result<DispatcherInfo, ApiError> {
        todo!()
    }

    async fn save_instance_schedule(&self, schedule: RawSchedule) -> Result<(), ApiError> {
        // TODO! バリデーション機能も実装すること
        let conn = self.get_connection()?;

        let id = schedule.id.to_string();
        let raw_str = serde_json::to_string(&schedule).unwrap();

        // id重複なら上書きするように変更。
        conn.execute(
            "INSERT INTO instance_schedule (id, schedule) VALUES (?1, ?2)",
            params![id, raw_str],
        )
        .map_err(|e| ApiError::Io {
            message: e.to_string(),
            details: Some(e.to_string()),
        })?;
        Ok(())
    }

    async fn load_instance_schedule(&self, schedule_id: Uuid) -> Result<RawSchedule, ApiError> {
        todo!()
    }

    async fn load_instance_schedule_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<RawSchedule, ApiError> {
        let _ = now;
        let conn = self.get_connection()?;
        let row = conn
            .query_row(
                "SELECT * FROM instance_schedule WHERE id = ?1",
                ["e466230f-428e-4305-b370-9f5314af95fb"],
                |row| {
                    Ok(InstanceScheduleRow {
                        id: row.get(0)?,
                        schedule: row.get(1)?,
                    })
                },
            )
            .map_err(|e| ApiError::Io {
                message: "スケジュールの取得に失敗しました。".to_string(),
                details: Some(e.to_string()),
            })?;
        let raw_schedule: RawSchedule =
            serde_json::from_str(&row.schedule).map_err(|e| ApiError::Io {
                message: "スケジュールのデシリアライズ(JSON👉️Raw)に失敗しました。".to_string(),
                details: Some(e.to_string()),
            })?;

        Ok(raw_schedule)
    }

    async fn save_master_schedule(&self, schedule: RawSchedule) -> Result<(), ApiError> {
        todo!()
    }
    async fn load_master_schedule(&self, id: Uuid) -> Result<RawSchedule, ApiError> {
        todo!()
    }
    async fn save_master_train_path(&self, train_path: RawTrainPath) -> Result<(), ApiError> {
        todo!()
    }
    async fn load_master_train_path(&self, id: Uuid) -> Result<RawTrainPath, ApiError> {
        todo!()
    }
}

fn rusqlite_err_to_api_err(err: rusqlite::Error, context: &str) -> ApiError {
    ApiError::Io {
        message: context.to_string(),
        details: Some(err.to_string()),
    }
}

struct InstanceScheduleRow {
    id: String,
    schedule: String,
}
