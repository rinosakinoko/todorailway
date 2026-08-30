use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{DraftTemplateScheduleId, TemplateScheduleId, TemplateTrainPathId};
use uuid::Uuid;

use crate::edit_session::{
    error::InvalidOperationError,
    models::{
        draft::{
            helper::{insert, reorder},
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
    SpaceTime { duration: TimeDelta, id_key: Uuid },
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftTemplateSchedule {
    id_source: TemplateScheduleId,
    draft_id: DraftTemplateScheduleId,
    name: String,
    note: Option<String>,
    start_time: NaiveTime,
    train_paths: Vec<TemplateTrainPathOrSpaceTimeForDraft>,
}

#[cfg(test)]
impl Default for DraftTemplateSchedule {
    fn default() -> Self {
        Self {
            id_source: TemplateScheduleId::new_v4(),
            draft_id: DraftTemplateScheduleId::new_v4(),
            name: String::new(),
            note: None,
            start_time: NaiveTime::from_hms_opt(0, 0, 0).unwrap(),
            train_paths: Vec::new(),
        }
    }
}

impl DraftTemplateSchedule {
    pub(crate) fn new(start_time: NaiveTime, name: String) -> Self {
        Self {
            id_source: TemplateScheduleId::new_v4(),
            draft_id: DraftTemplateScheduleId::new_v4(),
            name,
            note: None,
            start_time,
            train_paths: Vec::new(),
        }
    }

    pub(crate) fn restore(mapping: DraftTemplateScheduleRestoreMap) -> Result<Self, CoreEditError> {
        type POrTMap = TemplateTrainPathOrSpaceTimeForDraftRestoreMap;
        type POrT = TemplateTrainPathOrSpaceTimeForDraft;
        Ok(Self {
            id_source: mapping.id_source,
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
                    POrTMap::SpaceTime(duration) => Ok(POrT::SpaceTime {
                        duration,
                        id_key: Uuid::new_v4(),
                    }),
                })
                .collect::<Result<Vec<_>, _>>()?,
        })
    }

    pub(crate) fn id_source(&self) -> TemplateScheduleId {
        self.id_source
    }
    pub(crate) fn draft_id(&self) -> DraftTemplateScheduleId {
        self.draft_id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn start_time(&self) -> NaiveTime {
        self.start_time
    }
    pub(crate) fn train_paths(
        &self,
    ) -> impl Iterator<Item = &TemplateTrainPathOrSpaceTimeForDraft> {
        self.train_paths.iter()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_start_time(&mut self, start_time: NaiveTime) {
        self.start_time = start_time;
    }

    pub(crate) fn set_space_time_duration(
        &mut self,
        id_key: Uuid,
        duration: TimeDelta,
    ) -> Result<(), CoreEditError> {
        type P = TemplateTrainPathOrSpaceTimeForDraft;
        let space_time = self
            .train_paths
            .iter_mut()
            .filter_map(|p| match p {
                P::SpaceTime {
                    duration: d,
                    id_key: k,
                } => Some((d, k)),
                _ => None,
            })
            .find(|(_, k)| **k == id_key)
            .ok_or(InvalidOperationError::SpaceTimeIdNotFound { id_key })?;

        *space_time.0 = duration;
        Ok(())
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
            .push(TemplateTrainPathOrSpaceTimeForDraft::SpaceTime {
                duration,
                id_key: Uuid::new_v4(),
            });
    }
    pub(crate) fn insert_space_time(
        &mut self,
        index: usize,
        duration: TimeDelta,
    ) -> Result<(), CoreEditError> {
        let path = TemplateTrainPathOrSpaceTimeForDraft::SpaceTime {
            duration,
            id_key: Uuid::new_v4(),
        };
        insert(&mut self.train_paths, index, path, train_path_index_error)
    }

    pub(crate) fn reorder_train_path(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), CoreEditError> {
        reorder(&mut self.train_paths, from, to, train_path_index_error)
    }

    pub(crate) fn remove_train_path(
        &mut self,
        id: TemplateTrainPathId,
    ) -> Result<(), CoreEditError> {
        let old_len = self.train_paths.len();
        self.train_paths.retain(|p| match p {
            TemplateTrainPathOrSpaceTimeForDraft::TrainPath(path) => path.id() != id,
            _ => true,
        });
        let new_len = self.train_paths.len();
        if new_len == old_len {
            Err(InvalidOperationError::TemplateTrainPathIdNotFound { id }.into())
        } else {
            Ok(())
        }
    }

    pub(crate) fn remove_space_time(&mut self, id_key: Uuid) -> Result<(), CoreEditError> {
        let old_len = self.train_paths.len();
        self.train_paths.retain(|p| match p {
            TemplateTrainPathOrSpaceTimeForDraft::SpaceTime { id_key: k, .. } => *k != id_key,
            _ => true,
        });
        let new_len = self.train_paths.len();
        if new_len == old_len {
            Err(InvalidOperationError::SpaceTimeIdNotFound { id_key }.into())
        } else {
            Ok(())
        }
    }
}

fn train_path_index_error(len: usize, index: usize) -> CoreEditError {
    InvalidOperationError::InvalidIndexForTrainPaths { length: len, index }.into()
}
