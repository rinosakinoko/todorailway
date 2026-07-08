use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{DraftId, DraftVersionId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::{
    error::InvalidOperationError,
    models::{
        draft::template_schedule::restore_map::{
            DraftTemplateScheduleRestoreMap, TemplateTrainPathOrSpaceTimeForDraftRestoreMap,
        },
        TemplateTrainPath,
    },
    CoreEditError,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum TemplateTrainPathOrSpaceTimeForDraft {
    TrainPath(TemplateTrainPath),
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
    train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraft>,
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
    pub(crate) fn restore(mapping: DraftTemplateScheduleRestoreMap) -> Self {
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
                    TemplateTrainPathOrSpaceTimeForDraftRestoreMap::TrainPath(path) => {
                        TemplateTrainPathOrSpaceTimeForDraft::TrainPath(path)
                    }
                    TemplateTrainPathOrSpaceTimeForDraftRestoreMap::DeletedTrainPath(
                        train_path_id,
                    ) => TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(train_path_id),
                    TemplateTrainPathOrSpaceTimeForDraftRestoreMap::SpaceTime(duration) => {
                        TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration)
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
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn start_time(&self) -> Option<NaiveTime> {
        self.start_time
    }
    pub(crate) fn train_paths(
        &self,
    ) -> impl Iterator<Item = &TemplateTrainPathOrSpaceTimeForDraft> {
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

    pub(crate) fn push_train_path(&mut self, train_path: TemplateTrainPath) {
        self.train_paths
            .push(TemplateTrainPathOrSpaceTimeForDraft::TrainPath(train_path));
    }
    pub(crate) fn insert_train_path(
        &mut self,
        index: usize,
        train_path: TemplateTrainPath,
    ) -> Result<(), CoreEditError> {
        if index > self.train_paths.len() {
            return Err(InvalidOperationError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            }
            .into());
        }
        self.train_paths.insert(
            index,
            TemplateTrainPathOrSpaceTimeForDraft::TrainPath(train_path),
        );
        Ok(())
    }

    pub(crate) fn push_space_time(&mut self, duration: TimeDelta) {
        self.train_paths
            .push(TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration));
    }
    pub(crate) fn insert_space_time(
        &mut self,
        index: usize,
        duration: TimeDelta,
    ) -> Result<(), CoreEditError> {
        if index > self.train_paths.len() {
            return Err(InvalidOperationError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            }
            .into());
        }
        self.train_paths.insert(
            index,
            TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration),
        );
        Ok(())
    }

    pub(crate) fn reorder_train_path(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), CoreEditError> {
        if from >= self.train_paths.len() || to >= self.train_paths.len() {
            return Err(InvalidOperationError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index: from.max(to),
            }
            .into());
        }
        let element = self.train_paths.remove(from);
        self.train_paths.insert(to, element);
        Ok(())
    }

    pub(crate) fn remove_from_train_paths(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index >= self.train_paths.len() {
            return Err(InvalidOperationError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            }
            .into());
        }
        self.train_paths.remove(index);
        Ok(())
    }

    pub(crate) fn count_train_paths_without_space_times_and_deleted(&self) -> usize {
        self.train_paths
            .iter()
            .filter(|tp| matches!(tp, TemplateTrainPathOrSpaceTimeForDraft::TrainPath(_)))
            .count()
    }

    pub(crate) fn has_deleted_train_paths(&self) -> bool {
        self.train_paths.iter().any(|tp| {
            matches!(
                tp,
                TemplateTrainPathOrSpaceTimeForDraft::DeletedTrainPath(_)
            )
        })
    }
}
