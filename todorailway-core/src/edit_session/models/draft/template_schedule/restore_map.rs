use chrono::{NaiveTime, TimeDelta};
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftTemplateScheduleId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::TemplateTrainPathRestoreMap;

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeForDraftRestoreMap {
    TrainPath(TemplateTrainPathRestoreMap),

    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleRestoreMap {
    pub schedule_id: TemplateScheduleId,
    pub draft_id: DraftTemplateScheduleId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<NaiveTime>,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftRestoreMap>,
}

impl DraftTemplateScheduleRestoreMap {
    pub fn train_path_ids(&self) -> Vec<TemplateTrainPathId> {
        type PathOrTime = TemplateTrainPathOrSpaceTimeForDraftRestoreMap;
        self.train_paths
            .iter()
            .filter_map(|train_path| match train_path {
                PathOrTime::TrainPath(train_path) => Some(train_path.id),
                PathOrTime::DeletedTrainPath(train_path_id) => Some(*train_path_id),
                PathOrTime::SpaceTime(_) => None,
            })
            .collect()
    }
}
