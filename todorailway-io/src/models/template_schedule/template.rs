use serde::{Deserialize, Serialize};

use crate::IoTemplateTrainPath;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IoTemplateSchedule {
    pub id: String,
    pub name: String,
    pub note: Option<String>,
    pub start_time: String,      //  ISO 8601 形式の文字列
    pub cached_duration_ms: i64, // ミリ秒単位の時間
}

impl IoTemplateSchedule {
    pub fn into_restore_map(
        self,
        train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForRestore>,
    ) -> IoTemplateScheduleForRestore {
        IoTemplateScheduleForRestore {
            id: self.id,
            name: self.name,
            note: self.note,
            start_time: self.start_time,
            train_paths,
            cached_duration_ms: self.cached_duration_ms,
        }
    }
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

impl IoTemplateScheduleForPersistence {
    pub fn devide_schedule_and_train_paths(
        self,
    ) -> (
        IoTemplateSchedule,
        Vec<IoTemplateTrainPathOrSpaceTimeForPersistence>,
    ) {
        let schedule = IoTemplateSchedule {
            id: self.id,
            name: self.name,
            note: self.note,
            start_time: self.start_time,
            cached_duration_ms: self.cached_duration_ms,
        };
        let train_paths = self.train_paths;
        (schedule, train_paths)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IoTemplateTrainPathOrSpaceTimeForPersistence {
    TrainPath(String),
    SpaceTime(i64),
}
