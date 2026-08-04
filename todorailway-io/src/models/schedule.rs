use serde::{Deserialize, Serialize};

use crate::models::dispatch::{ActualData, DispatcherSnapshot};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoSchedule {
    pub id: String,
    pub version: u64,
    pub name: String,
    pub note: Option<String>,
    pub is_archived: bool, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub cached_duration_ms: i64, // ミリ秒単位の時間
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

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftSchedule {
    pub schedule_id: String,
    pub version: u64,
    pub draft_id: String,
    pub name: Option<String>,
    pub note: Option<String>,
    pub is_archived: Option<bool>,
    pub start_time: i64,
    pub train_paths_json: String,
    pub tasks_json: String,
}
