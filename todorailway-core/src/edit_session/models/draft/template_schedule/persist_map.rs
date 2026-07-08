use chrono::{NaiveTime, TimeDelta};
use serde::{Deserialize, Serialize};
use todorailway_types::{DraftId, DraftVersionId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::models::draft::template_schedule::for_edit::{
    DraftTemplateSchedule, TemplateTrainPathOrSpaceTimeForDraft,
};

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum TemplateTrainPathOrSpaceTimeForDraftPersistMap {
    TrainPath(TemplateTrainPathId),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Serialize, Deserialize, Clone, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DraftTemplateSchedulePersistMap {
    pub schedule_id: Option<TemplateScheduleId>,
    pub draft_id: DraftId,
    pub draft_version: DraftVersionId,
    pub name: Option<String>,
    pub note: Option<String>,
    pub start_time: Option<NaiveTime>,
    pub train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraftPersistMap>,
}

impl DraftTemplateSchedulePersistMap {
    pub fn train_path_ids(&self) -> Vec<TemplateTrainPathId> {
        self.train_paths
            .iter()
            .filter_map(|train_path| match train_path {
                TemplateTrainPathOrSpaceTimeForDraftPersistMap::TrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeForDraftPersistMap::DeletedTrainPath(train_path_id) => {
                    Some(*train_path_id)
                }
                TemplateTrainPathOrSpaceTimeForDraftPersistMap::SpaceTime(_) => None,
            })
            .collect()
    }
}

impl From<&DraftTemplateSchedule> for DraftTemplateSchedulePersistMap {
    fn from(value: &DraftTemplateSchedule) -> Self {
        Self {
            schedule_id: value.schedule_id(),
            draft_id: value.draft_id(),
            draft_version: value.draft_version(),
            name: value.name().map(|n| n.to_string()),
            note: value.note().map(|n| n.to_string()),
            start_time: value.start_time(),
            train_paths: value
                .train_paths()
                .map(|train_path| match train_path {
                    TemplateTrainPathOrSpaceTimeForDraft::TrainPath(validated_train_path) => {
                        TemplateTrainPathOrSpaceTimeForDraftPersistMap::TrainPath(
                            validated_train_path.id(),
                        )
                    }
                    TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration) => {
                        TemplateTrainPathOrSpaceTimeForDraftPersistMap::SpaceTime(*duration)
                    }
                    TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(train_path_id) => {
                        TemplateTrainPathOrSpaceTimeForDraftPersistMap::DeletedTrainPath(
                            *train_path_id,
                        )
                    }
                })
                .collect(),
        }
    }
}
