use serde::{Deserialize, Serialize};

use crate::models::persistence::{ActualData, DispatcherSnapshot};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoSchedule {
    pub id: String,
    pub version: i64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool,
    pub updated_at: Option<i64>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub train_paths_json: String,
    pub tasks_json: String,
    pub start_time: i64,
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct RestoreTriplet {
    pub schedule: IoSchedule,
    pub snapshot: DispatcherSnapshot,
    pub actual: ActualData,
}
