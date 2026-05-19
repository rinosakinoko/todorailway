use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, TransactionBehavior};
use std::{path::PathBuf, str::FromStr};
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

        // スナップショットは最新10件まで保持する。古いものから削除する。
        let snapshot_count: i64 = tx
            .query_row(
                r#"
            SELECT COUNT(*) FROM schedule_snapshot
            WHERE schedule_id = ?
            "#,
                [schedule_id.to_string()],
                |row| row.get(0),
            )
            .map_err(|e| rusqlite_err_to_api_err(e, "Failed to count snapshots"))?;

        if snapshot_count > 10 {
            let delete_result = tx
                .execute(
                    r#"
                DELETE FROM schedule_snapshot
                WHERE schedule_id = ?
                AND snapshot_version <= (
                    SELECT snapshot_version
                    FROM schedule_snapshot
                    WHERE schedule_id = ?
                    ORDER BY snapshot_version DESC
                    LIMIT 1 OFFSET 10
                )
                "#,
                    params![schedule_id.to_string(), schedule_id.to_string()],
                )
                .map_err(|e| rusqlite_err_to_api_err(e, "Failed to delete old snapshots"))?;
            println!(
                "Deleted {} old snapshots for schedule_id {}",
                delete_result, schedule_id
            );
        }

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

    async fn delete_snapshot_history(&self, schedule_id: Uuid) -> Result<(), ApiError> {
        let conn = self.get_connection()?;
        conn.execute(
            "DELETE FROM schedule_snapshot WHERE schedule_id = ?",
            [schedule_id.to_string()],
        )
        .map_err(|e| rusqlite_err_to_api_err(e, "Failed to delete snapshot history"))?;
        Ok(())
    }

    async fn load_snapshot_latest(&self, schedule_id: Uuid) -> Result<DispatcherInfo, ApiError> {
        let _ = schedule_id;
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

    async fn load_instance_schedule(
        &self,
        schedule_id: Uuid,
    ) -> Result<(RawSchedule, Option<DispatcherInfo>), ApiError> {
        let _ = schedule_id;
        todo!()
    }

    async fn load_instance_schedule_latest(
        &self,
        now: DateTime<Utc>,
    ) -> Result<(RawSchedule, Option<DispatcherInfo>), ApiError> {
        let _ = now;
        let conn = self.get_connection()?;
        let InstanceScheduleRow {
            schedule_json,
            snapshot_id,
        } = conn
            .query_row(
                "SELECT schedule_json,latest_snapshot_id FROM instance_schedule WHERE id = ?1",
                ["e466230f-428e-4305-b370-9f5314af95fb"],
                |row| {
                    Ok(InstanceScheduleRow {
                        schedule_json: row.get(0)?,
                        snapshot_id: row.get(1)?,
                    })
                },
            )
            .map_err(|e| ApiError::Io {
                message: "スケジュールの取得に失敗しました。".to_string(),
                details: Some(e.to_string()),
            })?;
        let raw_schedule: RawSchedule =
            serde_json::from_str(&schedule_json).map_err(|e| ApiError::Io {
                message: "スケジュールのデシリアライズ(JSON👉️Raw)に失敗しました。".to_string(),
                details: Some(e.to_string()),
            })?;

        let snapshot_id: Option<Uuid> = snapshot_id
            .map(|i| Uuid::from_str(&i))
            .transpose() // transpose()を使用して、Option<Result<Uuid, Error>>を Result<Option<Uuid>, Error>に変換！
            .map_err(|e| ApiError::Internal {
                message: "不正な形式のUuidが検出されました。".to_string(),
                details: Some(e.to_string()),
            })?;

        let Some(snapshot_id) = snapshot_id else {
            return Ok((raw_schedule, None));
        };

        let dispatcher_info_json: String = conn
            .query_row(
                "SELECT dispatcher_info_json FROM schedule_snapshot WHERE id = ?1",
                [snapshot_id.to_string()],
                |row| row.get(0),
            )
            .map_err(|e| ApiError::Io {
                message: "ディスパッチャー情報の取得に失敗しました。".to_string(),
                details: Some(e.to_string()),
            })?;

        let dispatcher_info: DispatcherInfo =
            serde_json::from_str(&dispatcher_info_json).map_err(|e| ApiError::Io {
                message:
                    "ディスパッチャー情報のデシリアライズ(JSON👉️DispatcherInfo)に失敗しました。"
                        .to_string(),
                details: Some(e.to_string()),
            })?;

        println!("dispatcher_info loaded: {:#?}", dispatcher_info);
        Ok((raw_schedule, Some(dispatcher_info)))
    }

    async fn save_master_schedule(&self, schedule: RawSchedule) -> Result<(), ApiError> {
        let _ = schedule;
        todo!()
    }
    async fn load_master_schedule(&self, id: Uuid) -> Result<RawSchedule, ApiError> {
        let _ = id;
        todo!()
    }
    async fn save_master_train_path(&self, train_path: RawTrainPath) -> Result<(), ApiError> {
        let _ = train_path;
        todo!()
    }
    async fn load_master_train_path(&self, id: Uuid) -> Result<RawTrainPath, ApiError> {
        let _ = id;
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
    schedule_json: String,
    snapshot_id: Option<String>,
}
