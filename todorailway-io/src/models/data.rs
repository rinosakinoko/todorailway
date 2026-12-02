use serde::{Deserialize, Serialize};

use crate::{
    IoDraftSchedule, IoDraftTemplateSchedule, IoDraftTemplateTrainPath, IoSchedule,
    IoTemplateSchedule, IoTemplateTrainPath,
};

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
    pub cashed_duration_ms: i64,
}
impl From<&IoSchedule> for IoScheduleSummary {
    fn from(schedule: &IoSchedule) -> Self {
        Self {
            schedule_id: schedule.id.clone(),
            version: schedule.version,
            is_archived: schedule.is_archived,
            name: schedule.name.clone(),
            start_time_unix_ms: schedule.start_time,
            cashed_duration_ms: schedule.cached_duration_ms,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateScheduleList {
    pub template_schedules: Vec<IoTemplateScheduleSummary>,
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
    pub template_train_paths: Vec<IoTemplateTrainPathSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoTemplateTrainPathSummary {
    pub template_train_path_id: String,
    pub name: String,
    pub train_type: String,
    pub cashed_duration_ms: i64,
}

impl From<&IoTemplateTrainPath> for IoTemplateTrainPathSummary {
    fn from(train_path: &IoTemplateTrainPath) -> Self {
        Self {
            template_train_path_id: train_path.id.clone(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.to_string(),
            cashed_duration_ms: train_path.cached_duration_ms,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftScheduleList {
    pub draft_schedules: Vec<IoDraftScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftScheduleSummary {
    pub draft_schedule_id: String,
    pub schedule_id_source: String,
    pub version: u64,
    pub name: String,
    pub start_time_unix_ms: i64,
}
impl From<&IoDraftSchedule> for IoDraftScheduleSummary {
    fn from(schedule: &IoDraftSchedule) -> Self {
        Self {
            draft_schedule_id: schedule.draft_id.clone(),
            schedule_id_source: schedule.id_source.clone(),
            version: schedule.version,
            name: schedule.name.clone(),
            start_time_unix_ms: schedule.start_time,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateScheduleList {
    pub draft_template_schedules: Vec<IoDraftTemplateScheduleSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateScheduleSummary {
    pub draft_template_schedule_id: String,
    pub template_schedule_id_source: String,
    pub name: String,
    pub start_time: String,
}

impl From<&IoDraftTemplateSchedule> for IoDraftTemplateScheduleSummary {
    fn from(schedule: &IoDraftTemplateSchedule) -> Self {
        Self {
            draft_template_schedule_id: schedule.draft_id.clone(),
            template_schedule_id_source: schedule.id_source.clone(),
            name: schedule.name.clone(),
            start_time: schedule.start_time.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateTrainPathList {
    pub draft_template_train_paths: Vec<IoDraftTemplateTrainPathSummary>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IoDraftTemplateTrainPathSummary {
    pub draft_template_train_path_id: String,
    pub template_train_path_id_source: String,
    pub name: String,
    pub train_type: String,
}

impl From<&IoDraftTemplateTrainPath> for IoDraftTemplateTrainPathSummary {
    fn from(train_path: &IoDraftTemplateTrainPath) -> Self {
        Self {
            draft_template_train_path_id: train_path.draft_id.clone(),
            template_train_path_id_source: train_path.id_source.clone(),
            name: train_path.name.clone(),
            train_type: train_path.train_type.to_string(),
        }
    }
}
