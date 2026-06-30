use chrono::{NaiveTime, TimeDelta};
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftId, DraftVersionId, TemplateScheduleId, TemplateTrainPathId};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeRestoreMap {
    // todo: ここTemplateTrainPathMappingを保持したい
    TrainPath(TemplateTrainPathId),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateScheduleRestoreMap {
    pub schedule_id: Option<TemplateScheduleId>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<NaiveTime>,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeRestoreMap>,
}

impl DraftTemplateScheduleRestoreMap {
    pub fn train_path_ids(&self) -> Vec<TemplateTrainPathId> {
        self.train_paths
            .iter()
            .filter_map(|train_path| match train_path {
                TemplateTrainPathOrSpaceTimeRestoreMap::TrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeRestoreMap::DeletedTrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeRestoreMap::SpaceTime(_) => None,
            })
            .collect()
    }
}
