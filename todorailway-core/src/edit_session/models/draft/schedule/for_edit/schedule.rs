use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Utc};
use nonempty_collections::NonEmptyIterator;
use todorailway_types::{
    DraftId, DraftVersionId, ScheduleId, ScheduleVersionId, TimelineElementId,
};

use crate::edit_session::{
    error::InvalidOperationError,
    models::draft::schedule::{
        for_edit::{
            task::DraftTask,
            train_path::{DraftTrainPath, DraftTrainPathOrSpaceTime},
        },
        mapping::DraftScheduleMapping,
    },
    CoreEditError, Draft, TemplateSchedule, TemplateTrainPath, TemplateTrainPathRestoreMap,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftSchedule {
    schedule_key: (ScheduleId, ScheduleVersionId),
    draft_id: DraftId,
    draft_version: DraftVersionId,
    name: Option<String>,
    note: Option<String>,
    is_archived: Option<bool>,
    start_time: Option<DateTime<Utc>>,
    train_paths: Vec<DraftTrainPathOrSpaceTime>,
    tasks: Vec<DraftTask>,
}
impl Default for DraftSchedule {
    fn default() -> Self {
        Self {
            schedule_key: (ScheduleId::new_v4(), ScheduleVersionId::default()),
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: None,
            note: None,
            is_archived: None,
            start_time: None,
            train_paths: Vec::new(),
            tasks: Vec::new(),
        }
    }
}

impl DraftSchedule {
    pub(crate) fn restore(mapping: DraftScheduleMapping) -> Self {
        Self {
            schedule_key: mapping.schedule_key,
            draft_id: mapping.draft_id,
            draft_version: mapping.draft_version,
            name: mapping.name,
            note: mapping.note,
            is_archived: mapping.is_archived,
            start_time: mapping.start_time,
            train_paths: mapping
                .train_paths
                .into_iter()
                .map(DraftTrainPathOrSpaceTime::restore)
                .collect(),
            tasks: mapping.tasks.into_iter().map(DraftTask::restore).collect(),
        }
    }

    pub(crate) fn new_with_template(schedule: &TemplateSchedule, target_date: NaiveDate) -> Self {
        let start_naive_datetime = target_date.and_time(schedule.start_time());
        let start_datetime = Utc.from_utc_datetime(&start_naive_datetime);
        Self {
            schedule_key: (ScheduleId::new_v4(), ScheduleVersionId::default()),
            draft_id: DraftId::new_v4(),
            draft_version: DraftVersionId::default(),
            name: schedule.name().to_string().into(),
            note: schedule.note().map(Into::into),
            is_archived: None,
            start_time: Some(start_datetime),
            train_paths: schedule
                .train_paths()
                .map(DraftTrainPathOrSpaceTime::new_with_template)
                .collect(),
            tasks: Vec::new(),
        }
    }
    pub(crate) fn schedule_key(&self) -> (ScheduleId, ScheduleVersionId) {
        self.schedule_key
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
    pub(crate) fn is_archived(&self) -> Option<bool> {
        self.is_archived
    }
    pub(crate) fn start_time(&self) -> Option<DateTime<Utc>> {
        self.start_time
    }
    pub(crate) fn train_paths(&self) -> impl Iterator<Item = &DraftTrainPathOrSpaceTime> {
        self.train_paths.iter()
    }
    pub(crate) fn train_paths_len(&self) -> usize {
        self.train_paths.len()
    }
    pub(crate) fn tasks(&self) -> impl Iterator<Item = &DraftTask> {
        self.tasks.iter()
    }
    pub(crate) fn tasks_len(&self) -> usize {
        self.tasks.len()
    }
    pub(crate) fn segment_ids<'a>(
        &'a self,
    ) -> impl Iterator<Item = TimelineElementId> + 'a + Clone {
        self.train_paths
            .iter()
            .filter_map(|p| match p {
                DraftTrainPathOrSpaceTime::TrainPath(p) => Some(p),
                DraftTrainPathOrSpaceTime::SpaceTime(_) => None,
            })
            .flat_map(|p| p.segment_ids())
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = Some(name);
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_start_time(&mut self, start_time: DateTime<Utc>) {
        self.start_time = Some(start_time);
    }
    pub(crate) fn train_paths_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTrainPathOrSpaceTime> {
        self.train_paths.iter_mut()
    }
    pub(crate) fn tasks_mut(&mut self) -> impl Iterator<Item = &mut DraftTask> {
        self.tasks.iter_mut()
    }

    pub(crate) fn push_train_path(&mut self) {
        self.train_paths.push(DraftTrainPathOrSpaceTime::TrainPath(
            DraftTrainPath::default(),
        ));
    }

    pub(crate) fn insert_train_path(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index > self.train_paths.len() {
            return Err(InvalidOperationError::InvalidIndexForTrainPaths {
                length: self.train_paths.len(),
                index,
            }
            .into());
        }
        self.train_paths.insert(
            index,
            DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::default()),
        );
        Ok(())
    }
    pub(crate) fn push_train_path_from_template(&mut self, template: &TemplateTrainPath) {
        self.train_paths.push(DraftTrainPathOrSpaceTime::TrainPath(
            DraftTrainPath::new_with_template(template),
        ));
    }
    pub(crate) fn insert_train_path_from_template(
        &mut self,
        index: usize,
        template: &TemplateTrainPath,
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
            DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::new_with_template(template)),
        );
        Ok(())
    }
    pub(crate) fn push_space_time(&mut self, duration: TimeDelta) {
        self.train_paths
            .push(DraftTrainPathOrSpaceTime::SpaceTime(duration));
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
        self.train_paths
            .insert(index, DraftTrainPathOrSpaceTime::SpaceTime(duration));
        Ok(())
    }
    pub(crate) fn remove_train_path_or_space_time(
        &mut self,
        index: usize,
    ) -> Result<(), CoreEditError> {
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
    pub(crate) fn reorder_train_path_or_space_time(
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

    pub(crate) fn push_task(&mut self) {
        self.tasks.push(DraftTask::default());
    }
    pub(crate) fn insert_task(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index > self.tasks.len() {
            return Err(InvalidOperationError::InvalidIndexForTasks {
                length: self.tasks.len(),
                index,
            }
            .into());
        }
        self.tasks.insert(index, DraftTask::default());
        Ok(())
    }
    pub(crate) fn remove_task(&mut self, index: usize) -> Result<(), CoreEditError> {
        if index >= self.tasks.len() {
            return Err(InvalidOperationError::InvalidIndexForTasks {
                length: self.tasks.len(),
                index,
            }
            .into());
        }
        self.tasks.remove(index);
        Ok(())
    }
    pub(crate) fn reorder_task(&mut self, from: usize, to: usize) -> Result<(), CoreEditError> {
        if from >= self.tasks.len() || to >= self.tasks.len() {
            return Err(InvalidOperationError::InvalidIndexForTasks {
                length: self.tasks.len(),
                index: from.max(to),
            }
            .into());
        }
        let task = self.tasks.remove(from);
        self.tasks.insert(to, task);
        Ok(())
    }
}
