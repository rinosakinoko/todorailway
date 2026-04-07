use std::{
    path::{Path, PathBuf},
    str::FromStr,
    time::Duration,
};

use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};

use todorailway_contracts::{ApiError, RawSchedule, RawTrainPath};
use todorailway_io::TodorailwayStore;
use todorailway_mock::mocks::mock_1::mock_1;

use uuid::Uuid;

pub struct TauriStore {
    app_dir_path: PathBuf,
}

impl TauriStore {
    pub fn new(app_dir_path: PathBuf) -> Result<Self, ApiError> {
        init_database(&app_dir_path)?;
        Ok(Self { app_dir_path })
    }

    fn get_connection(&self) -> Result<Connection, ApiError> {
        let db_path = self.app_dir_path.join("todorailway.db");
        let conn = Connection::open(db_path).map_err(|e| ApiError::Io {
            message: "SQL connection fialed".to_string(),
            details: Some(e.to_string()),
        })?;
        Ok(conn)
    }
}
fn init_database(app_dir_path: &Path) -> Result<(), ApiError> {
    let db_path = app_dir_path.join("todorailway.db");
    if !db_path.exists() {
        let conn = Connection::open(db_path).map_err(|e| ApiError::Io {
            message: "SQL connection fialed".to_string(),
            details: Some(e.to_string()),
        })?;

        const INIT_SQLS: [&str; 4] = [
            include_str!("sql/init_instance_schedule.sql"),
            include_str!("sql/init_master_schedule.sql"),
            include_str!("sql/init_master_train_path.sql"),
            include_str!("sql/init_snapshot.sql"),
        ];

        for sql in INIT_SQLS {
            conn.execute(sql, ()).map_err(|e| ApiError::Io {
                message: e.to_string(),
                details: Some(e.to_string()),
            })?;
        }
        let mock = mock_1();

        let mock = serde_json::to_string(&mock).unwrap();
        conn.execute(
            "INSERT INTO instance_schedule (id, schedule) VALUES (?1, ?2)",
            params!["e466230f-428e-4305-b370-9f5314af95fb", mock],
        )
        .map_err(|e| ApiError::Io {
            message: e.to_string(),
            details: Some(e.to_string()),
        })?;
    }
    Ok(())
}
#[async_trait::async_trait]
impl TodorailwayStore for TauriStore {
    async fn save_snapshot_latest(
        &self,
        now: DateTime<Utc>,
        snapshot_json: String,
    ) -> Result<(), ApiError> {
        todo!()
    }

    async fn load_snapshot_latest(&self) -> Result<RawSchedule, ApiError> {
        todo!()
    }

    async fn save_instance_schedule(&self, schedule: RawSchedule) -> Result<(), ApiError> {
        // TODO! バリデーション機能も実装すること
        let conn = self.get_connection()?;

        let id = schedule.id.to_string();
        let raw_str = serde_json::to_string(&schedule).unwrap();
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
                message: e.to_string(),
                details: Some(e.to_string()),
            })?;
        let raw_schedule: RawSchedule =
            serde_json::from_str(&row.schedule).map_err(|e| ApiError::Io {
                message: e.to_string(),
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
    async fn load_mastertrain_path(&self, id: Uuid) -> Result<RawTrainPath, ApiError> {
        todo!()
    }
}

struct InstanceScheduleRow {
    id: String,
    schedule: String,
}
