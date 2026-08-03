use serde::{Deserialize, Serialize};

use crate::{IoTemplateTrainPath, error::IoErrorKind};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IoTemplateSchedule {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub start_time: String,      //  ISO 8601 形式の文字列
    pub cached_duration_ms: i64, // ミリ秒単位の時間
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateScheduleForRestore {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub start_time: String, //  ISO 8601 形式の文字列
    pub train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForRestore>,
    pub cached_duration_ms: i64, // ミリ秒単位の時間
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IoTemplateTrainPathOrSpaceTimeForRestore {
    TrainPath(IoTemplateTrainPath),
    DeletedTrainPath(String), // TemplateTrainPathId
    SpaceTime(i64),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateScheduleForPersistence {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub start_time: String, //  ISO 8601 形式の文字列
    pub train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForPersistence>,
    pub cached_duration_ms: i64, // ミリ秒単位の時間
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IoTemplateTrainPathOrSpaceTimeForPersistence {
    TrainPath(String),
    SpaceTime(i64),
}

pub struct IoTemplateScheduleItems {
    // schedule_idとorder_indexの組み合わせで一意に決まる
    pub template_schedule_id: String,
    pub order_index: usize,
    pub kind: IoTemplateScheduleItemKind,
}

pub enum IoTemplateScheduleItemKind {
    TrainPath(String), // TemplateTrainPathId
    SpaceTime(i64),    // ミリ秒単位の時間
}
const KIND_TRAIN_PATH: &str = "train_path";
const KIND_SPACE_TIME: &str = "space_time";
impl IoTemplateScheduleItemKind {
    /// (kind, train_path_id, duration_ms)の組み合わせに変換する
    pub fn into_db_parts(self) -> (String, Option<String>, Option<i64>) {
        type K = IoTemplateScheduleItemKind;
        match self {
            K::TrainPath(train_path_id) => (KIND_TRAIN_PATH.to_string(), Some(train_path_id), None),
            K::SpaceTime(duration_ms) => (KIND_SPACE_TIME.to_string(), None, Some(duration_ms)),
        }
    }
    pub fn from_db_parts(
        kind: &str,
        train_path_id: Option<String>,
        duration_ms: Option<i64>,
    ) -> Result<Self, IoErrorKind> {
        match (kind, train_path_id, duration_ms) {
            (KIND_TRAIN_PATH, Some(train_path_id), None) => {
                Ok(IoTemplateScheduleItemKind::TrainPath(train_path_id))
            }
            (KIND_SPACE_TIME, None, Some(duration_ms)) => {
                Ok(IoTemplateScheduleItemKind::SpaceTime(duration_ms))
            }
            _ => Err(IoErrorKind::BrokenDataDetected {
                source: None,
                details: Some("ScheduleItemKindのDBからの復元に失敗しました。kind, train_path_id, duration_msの組み合わせが不正です。".to_string()),
            }),
        }
    }
}
