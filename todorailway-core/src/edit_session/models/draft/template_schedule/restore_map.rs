use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{DraftId, DraftVersionId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::TemplateTrainPath;

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TemplateTrainPathOrSpaceTimeForDraftRestoreMap {
    TrainPath(TemplateTrainPath),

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
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftRestoreMap>,
}

impl DraftTemplateScheduleRestoreMap {
    pub fn train_path_ids(&self) -> Vec<TemplateTrainPathId> {
        self.train_paths
            .iter()
            .filter_map(|train_path| match train_path {
                TemplateTrainPathOrSpaceTimeForDraftRestoreMap::TrainPath(train_path) => {
                    Some(train_path.id())
                }
                TemplateTrainPathOrSpaceTimeForDraftRestoreMap::DeletedTrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeForDraftRestoreMap::SpaceTime(_) => None,
            })
            .collect()
    }
}
