use serde::{Deserialize, Serialize};

use crate::IoTemplateTrainPath;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IoDraftTemplateSchedule {
    pub id: String,
    pub draft_id: String,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<String>, // ISO 8601 形式の文字列
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateScheduleForRestore {
    pub id: String,
    pub draft_id: String,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<String>, // ISO 8601 形式の文字列
    pub train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForDraftRestore>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IoTemplateTrainPathOrSpaceTimeForDraftRestore {
    TrainPath(IoTemplateTrainPath),
    DeletedTrainPath(String), // TemplateTrainPathId
    SpaceTime(i64),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateScheduleForPersistence {
    pub id: String,
    pub draft_id: String,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<String>, // ISO 8601 形式の文字列
    pub train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForDraftPersistence>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IoTemplateTrainPathOrSpaceTimeForDraftPersistence {
    TrainPath(String),
    DeletedTrainPath(String), // TemplateTrainPathId
    SpaceTime(i64),
}
