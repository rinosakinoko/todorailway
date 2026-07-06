use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{DraftId, DraftVersionId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::ValidatedTemplateTrainPath;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TemplateTrainPathOrSpaceTimeRestoreMap {
    // todo: ここドメインモデルをおきたい
    TrainPath(ValidatedTemplateTrainPath),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Clone, Eq, PartialEq)]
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
                TemplateTrainPathOrSpaceTimeRestoreMap::TrainPath(train_path) => {
                    Some(train_path.id())
                }
                TemplateTrainPathOrSpaceTimeRestoreMap::DeletedTrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeRestoreMap::SpaceTime(_) => None,
            })
            .collect()
    }
}
