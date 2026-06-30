use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{DraftId, DraftVersionId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::{
    models::{
        draft::template_schedule::restore_map::{
            DraftTemplateScheduleRestoreMap, TemplateTrainPathOrSpaceTimeRestoreMap,
        },
        ValidatedTemplateTrainPath,
    },
    EditError,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum TemplateTrainPathOrSpaceTime {
    // todo: ここTemplateTrainPathを保持したい。validatedじゃないやつ
    TrainPath(ValidatedTemplateTrainPath),
    DeletedTrainPath(TemplateTrainPathId),
    SpaceTime(TimeDelta),
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateSchedule {
    schedule_id: Option<TemplateScheduleId>,
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    note: Option<String>,
    start_time: Option<NaiveTime>,
    train_paths: Vec<TemplateTrainPathOrSpaceTime>,
}
impl Default for DraftTemplateSchedule {
    fn default() -> Self {
        Self {
            schedule_id: None,
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            note: None,
            start_time: None,
            train_paths: Vec::new(),
        }
    }
}

impl DraftTemplateSchedule {
    pub(crate) fn from_mapping(
        mapping: DraftTemplateScheduleRestoreMap,
        train_paths: Vec<ValidatedTemplateTrainPath>,
    ) -> Self {
        Self {
            schedule_id: mapping.schedule_id,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            note: mapping.note,
            start_time: mapping.start_time,
            train_paths: mapping
                .train_paths
                .into_iter()
                .map(|mapping| match mapping {
                    TemplateTrainPathOrSpaceTimeRestoreMap::TrainPath(train_path_id) => train_paths
                        .iter()
                        .find(|train_path| train_path.id() == train_path_id)
                        .cloned()
                        .map(TemplateTrainPathOrSpaceTime::TrainPath)
                        .unwrap_or_else(|| {
                            TemplateTrainPathOrSpaceTime::DeletedTrainPath(train_path_id)
                        }),
                    TemplateTrainPathOrSpaceTimeRestoreMap::DeletedTrainPath(train_path_id) => {
                        TemplateTrainPathOrSpaceTime::DeletedTrainPath(train_path_id)
                    }
                    TemplateTrainPathOrSpaceTimeRestoreMap::SpaceTime(duration) => {
                        TemplateTrainPathOrSpaceTime::SpaceTime(duration)
                    }
                })
                .collect(),
        }
    }

    pub(crate) fn schedule_id(&self) -> Option<TemplateScheduleId> {
        self.schedule_id
    }
    pub(crate) fn draft_id(&self) -> DraftId {
        self.draft_id
    }
    pub(crate) fn draft_version(&self) -> DraftVersionId {
        self.draft_version
    }
    pub(crate) fn name(&self) -> Option<&String> {
        self.name.as_ref()
    }
    pub(crate) fn note(&self) -> Option<&String> {
        self.note.as_ref()
    }
    pub(crate) fn start_time(&self) -> Option<NaiveTime> {
        self.start_time
    }
    pub(crate) fn train_paths(&self) -> impl Iterator<Item = &TemplateTrainPathOrSpaceTime> {
        self.train_paths.iter()
    }
    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_start_time(&mut self, start_time: NaiveTime) {
        self.start_time = Some(start_time);
    }

    pub(crate) fn push_train_path(&mut self, train_path: ValidatedTemplateTrainPath) {
        self.train_paths
            .push(TemplateTrainPathOrSpaceTime::TrainPath(train_path));
    }
    pub(crate) fn insert_train_path(
        &mut self,
        index: usize,
        train_path: ValidatedTemplateTrainPath,
    ) -> Result<(), EditError> {
        if index > self.train_paths.len() {
            return Err(EditError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            });
        }
        self.train_paths
            .insert(index, TemplateTrainPathOrSpaceTime::TrainPath(train_path));
        Ok(())
    }

    pub(crate) fn push_space_time(&mut self, duration: TimeDelta) {
        self.train_paths
            .push(TemplateTrainPathOrSpaceTime::SpaceTime(duration));
    }
    pub(crate) fn insert_space_time(
        &mut self,
        index: usize,
        duration: TimeDelta,
    ) -> Result<(), EditError> {
        if index > self.train_paths.len() {
            return Err(EditError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            });
        }
        self.train_paths
            .insert(index, TemplateTrainPathOrSpaceTime::SpaceTime(duration));
        Ok(())
    }

    pub(crate) fn reorder_train_path(&mut self, from: usize, to: usize) -> Result<(), EditError> {
        if from >= self.train_paths.len() || to >= self.train_paths.len() {
            return Err(EditError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index: from.max(to),
            });
        }
        let element = self.train_paths.remove(from);
        self.train_paths.insert(to, element);
        Ok(())
    }

    pub(crate) fn remove_from_train_paths(&mut self, index: usize) -> Result<(), EditError> {
        if index >= self.train_paths.len() {
            return Err(EditError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            });
        }
        self.train_paths.remove(index);
        Ok(())
    }

    pub(crate) fn count_train_paths_without_space_times_and_deleted(&self) -> usize {
        self.train_paths
            .iter()
            .filter(|tp| matches!(tp, TemplateTrainPathOrSpaceTime::TrainPath(_)))
            .count()
    }

    pub(crate) fn has_deleted_train_paths(&self) -> bool {
        self.train_paths
            .iter()
            .any(|tp| matches!(tp, TemplateTrainPathOrSpaceTime::DeletedTrainPath(_)))
    }
}
