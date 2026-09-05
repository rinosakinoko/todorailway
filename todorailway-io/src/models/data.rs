use serde::{Deserialize, Serialize};

use crate::{IoSchedule, IoTemplateSchedule, IoTemplateTrainPath};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoScheduleList {
    pub schedules: Vec<IoScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoScheduleSummary {
    pub schedule_id: String,
    pub version: u64,
    pub is_archived: bool,
    pub name: String,
    pub start_time_unix_ms: i64,
}
impl From<&IoSchedule> for IoScheduleSummary {
    fn from(schedule: &IoSchedule) -> Self {
        Self {
            schedule_id: schedule.id.clone(),
            version: schedule.version,
            is_archived: schedule.is_archived,
            name: schedule.name.clone(),
            start_time_unix_ms: schedule.start_time,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateScheduleList {
    pub schedules: Vec<IoTemplateScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateScheduleSummary {
    pub template_schedule_id: String,
    pub name: String,
    pub start_time: String,
}

impl From<&IoTemplateSchedule> for IoTemplateScheduleSummary {
    fn from(schedule: &IoTemplateSchedule) -> Self {
        Self {
            template_schedule_id: schedule.id.clone(),
            name: schedule.name.clone(),
            start_time: schedule.start_time.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateTrainPathList {
    pub train_paths: Vec<IoTemplateTrainPathSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateTrainPathSummary {
    pub template_train_path_id: String,
    pub name: String,
    pub train_type: String,
}

impl From<&IoTemplateTrainPath> for IoTemplateTrainPathSummary {
    fn from(train_path: &IoTemplateTrainPath) -> Self {
        Self {
            template_train_path_id: train_path.id.clone(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.to_string(),
        }
    }
}
