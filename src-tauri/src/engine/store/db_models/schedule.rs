use serde::{Deserialize, Serialize};
use todorailway_io::{IoError, IoSchedule};
use todorailway_types::{ScheduleId, ScheduleVersionId};

use crate::engine::store::db_models::{try_string_into_uuid, try_timestamp_millis_into_datetime};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DbScheduleColumns {
    pub id: String,
    pub version: i64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<i64>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths_json: String,
    pub tasks_json: String,
}

impl TryFrom<DbScheduleColumns> for IoSchedule {
    type Error = IoError;
    fn try_from(db: DbScheduleColumns) -> Result<Self, Self::Error> {
        Ok(IoSchedule {
            id: ScheduleId::new(try_string_into_uuid("IoSchedule.id", db.id)?),
            version: ScheduleVersionId::new(db.version),
            name: db.name,
            note: db.note,
            is_archived: db.is_archived,
            updated_at: db
                .updated_at
                .map(|millis| try_timestamp_millis_into_datetime("IoSchedule.updated_at", millis))
                .transpose()?,
            train_paths: serde_json::from_str(&db.train_paths_json).map_err(|e| {
                IoError::BrokenDataDetected {
                    details: "Failed to parse train_paths_json".to_string(),
                    source: Some(Box::new(e)),
                }
            })?,
            tasks: serde_json::from_str(&db.tasks_json).map_err(|e| {
                IoError::BrokenDataDetected {
                    details: "Failed to parse tasks_json".to_string(),
                    source: Some(Box::new(e)),
                }
            })?,
        })
    }
}

// todo: train_paths_jsonとtasks_jsonのパースに失敗した場合のエラー処理をちゃんと書く。とりま仮でunwrap_or_elseで空の配列を返すようにしてます。
impl From<IoSchedule> for DbScheduleColumns {
    fn from(io: IoSchedule) -> Self {
        DbScheduleColumns {
            id: io.id.to_string(),
            version: io.version.value(),
            name: io.name,
            note: io.note,
            is_archived: io.is_archived,
            updated_at: io.updated_at.map(|dt| dt.timestamp_millis()),
            train_paths_json: serde_json::to_string(&io.train_paths)
                .unwrap_or_else(|_| "[]".to_string()),
            tasks_json: serde_json::to_string(&io.tasks).unwrap_or_else(|_| "[]".to_string()),
        }
    }
}
