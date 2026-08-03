use serde::{Deserialize, Serialize};

use crate::{IoTemplateScheduleItemKind, IoTemplateTrainPath};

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

impl From<IoTemplateTrainPathOrSpaceTimeForPersistence> for IoTemplateScheduleItemKind {
    fn from(value: IoTemplateTrainPathOrSpaceTimeForPersistence) -> Self {
        type T = IoTemplateTrainPathOrSpaceTimeForPersistence;
        match value {
            T::TrainPath(p) => Self::TemplateTrainPath(p),
            T::SpaceTime(d) => Self::SpaceTime(d),
        }
    }
}
