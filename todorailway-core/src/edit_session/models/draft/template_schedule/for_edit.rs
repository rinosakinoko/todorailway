use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{DraftTemplateScheduleId, TemplateScheduleId, TemplateTrainPathId};

use crate::edit_session::{
    error::InvalidOperationError,
    models::{
        draft::{
            helper::{insert, remove, reorder},
            template_schedule::restore_map::{
                DraftTemplateScheduleRestoreMap, TemplateTrainPathOrSpaceTimeForDraftRestoreMap,
            },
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
    schedule_id: TemplateScheduleId,
    draft_id: DraftTemplateScheduleId,
    name: Option<String>,
    note: Option<String>,
    start_time: Option<NaiveTime>,
    train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraft>,
}
impl Default for DraftTemplateSchedule {
    fn default() -> Self {
        Self {
            schedule_id: TemplateScheduleId::new_v4(),
            draft_id: DraftTemplateScheduleId::new_v4(),
            name: None,
            note: None,
            start_time: None,
            train_paths: Vec::new(),
        }
    }
}

impl DraftTemplateSchedule {
    pub(crate) fn restore(mapping: DraftTemplateScheduleRestoreMap) -> Result<Self, CoreEditError> {
        type POrTMap = TemplateTrainPathOrSpaceTimeForDraftRestoreMap;
        type POrT = TemplateTrainPathOrSpaceTimeForDraft;
        Ok(Self {
            schedule_id: mapping.schedule_id,
            draft_id: mapping.draft_id,
            name: mapping.name,
            note: mapping.note,
            start_time: mapping.start_time,
            train_paths: mapping
                .train_paths
                .into_iter()
                .map(|mapping| match mapping {
                    POrTMap::TrainPath(path) => path.try_into().map(POrT::TrainPath),
                    POrTMap::DeletedTrainPath(train_path_id) => {
                        Ok(POrT::DeletedTrainPath(train_path_id))
                    }
                    POrTMap::SpaceTime(duration) => Ok(POrT::SpaceTime(duration)),
                })
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    pub(crate) fn schedule_id(&self) -> TemplateScheduleId {
        self.schedule_id
    }
    pub(crate) fn draft_id(&self) -> DraftTemplateScheduleId {
        self.draft_id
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
        let path = TemplateTrainPathOrSpaceTimeForDraft::TrainPath(train_path);
        insert(&mut self.train_paths, index, path, train_path_index_error)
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
        let path = TemplateTrainPathOrSpaceTimeForDraft::SpaceTime(duration);
        insert(&mut self.train_paths, index, path, train_path_index_error)
    }

    pub(crate) fn reorder_train_path(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), CoreEditError> {
        reorder(&mut self.train_paths, from, to, train_path_index_error)
    }

    pub(crate) fn remove_from_train_paths(&mut self, index: usize) -> Result<(), CoreEditError> {
        remove(&mut self.train_paths, index, train_path_index_error)
    }
}

fn train_path_index_error(len: usize, index: usize) -> CoreEditError {
    InvalidOperationError::InvalidIndexForTrainPaths { length: len, index }.into()
}
