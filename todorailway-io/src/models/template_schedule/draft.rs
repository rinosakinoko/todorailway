use serde::{Deserialize, Serialize};

use crate::IoTemplateTrainPath;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct IoDraftTemplateSchedule {
    pub id_source: String,
    pub draft_id: String,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<String>, // ISO 8601 形式の文字列
}

impl IoDraftTemplateSchedule {
    pub fn into_restore_map(
        self,
        train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForDraftRestore>,
    ) -> IoDraftTemplateScheduleForRestore {
        IoDraftTemplateScheduleForRestore {
            id_source: self.id_source,
            draft_id: self.draft_id,
            name: self.name,
            note: self.note,
            start_time: self.start_time,
            train_paths,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateScheduleForRestore {
    pub id_source: String,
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
    pub id_source: String,
    pub draft_id: String,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<String>, // ISO 8601 形式の文字列
    pub train_paths: Vec<IoTemplateTrainPathOrSpaceTimeForDraftPersistence>,
}

impl IoDraftTemplateScheduleForPersistence {
    pub fn devide_schedule_and_train_paths(
        self,
    ) -> (
        IoDraftTemplateSchedule,
        Vec<IoTemplateTrainPathOrSpaceTimeForDraftPersistence>,
    ) {
        let schedule = IoDraftTemplateSchedule {
            id_source: self.id_source,
            draft_id: self.draft_id,
            name: self.name,
            note: self.note,
            start_time: self.start_time,
        };
        let train_paths = self.train_paths;
        (schedule, train_paths)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum IoTemplateTrainPathOrSpaceTimeForDraftPersistence {
    TrainPath(String),
    DeletedTrainPath(String), // TemplateTrainPathId
    SpaceTime(i64),
}
