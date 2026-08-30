use chrono::{DateTime, NaiveDate, TimeDelta, TimeZone, Utc};
use nonempty_collections::NonEmptyIterator;
use todorailway_types::{
    DraftScheduleId, ScheduleId, ScheduleVersionId, TaskId, TimelineElementId, TrainPathId,
    TrainType,
};
use uuid::Uuid;

use crate::edit_session::{
    error::InvalidOperationError,
    models::draft::{
        helper::{insert, reorder},
        schedule::{
            for_edit::{
                task::DraftTask,
                train_path::{DraftTrainPath, DraftTrainPathOrSpaceTime},
            },
            mapping::DraftScheduleMapping,
        },
    },
    CoreEditError, TemplateSchedule, TemplateTrainPath,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct DraftSchedule {
    key_source: (ScheduleId, ScheduleVersionId),
    draft_id: DraftScheduleId,
    name: String,
    note: Option<String>,
    is_archived: Option<bool>,
    start_time: DateTime<Utc>,
    train_paths: Vec<DraftTrainPathOrSpaceTime>,
    tasks: Vec<DraftTask>,
}

impl DraftSchedule {
    pub(crate) fn new(start_time: DateTime<Utc>, name: String) -> Self {
        Self {
            key_source: (ScheduleId::new_v4(), ScheduleVersionId::default()),
            draft_id: DraftScheduleId::new_v4(),
            name,
            note: None,
            is_archived: None,
            start_time,
            train_paths: Vec::new(),
            tasks: Vec::new(),
        }
    }
    pub(crate) fn restore(mapping: DraftScheduleMapping) -> Self {
        Self {
            key_source: mapping.key_source,
            draft_id: mapping.draft_id,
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
            key_source: (ScheduleId::new_v4(), ScheduleVersionId::default()),
            draft_id: DraftScheduleId::new_v4(),
            name: schedule.name().to_string(),
            note: schedule.note().map(Into::into),
            is_archived: None,
            start_time: start_datetime,
            train_paths: schedule
                .train_paths()
                .map(DraftTrainPathOrSpaceTime::new_with_template)
                .collect(),
            tasks: Vec::new(),
        }
    }
    pub(crate) fn key_source(&self) -> (ScheduleId, ScheduleVersionId) {
        self.key_source
    }
    pub(crate) fn draft_id(&self) -> DraftScheduleId {
        self.draft_id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&String> {
        self.note.as_ref()
    }
    pub(crate) fn is_archived(&self) -> Option<bool> {
        self.is_archived
    }
    pub(crate) fn start_time(&self) -> DateTime<Utc> {
        self.start_time
    }
    pub(crate) fn train_paths(&self) -> impl Iterator<Item = &DraftTrainPathOrSpaceTime> {
        self.train_paths.iter()
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &DraftTask> {
        self.tasks.iter()
    }

    pub(crate) fn element_ids<'a>(
        &'a self,
    ) -> impl Iterator<Item = TimelineElementId> + 'a + Clone {
        self.train_paths
            .iter()
            .filter_map(|p| match p {
                DraftTrainPathOrSpaceTime::TrainPath(p) => Some(p),
                DraftTrainPathOrSpaceTime::SpaceTime { .. } => None,
            })
            .flat_map(|p| p.element_ids())
    }

    pub(crate) fn set_name(&mut self, name: String) {
        self.name = name;
    }
    pub(crate) fn set_note(&mut self, note: Option<String>) {
        self.note = note;
    }
    pub(crate) fn set_start_time(&mut self, start_time: DateTime<Utc>) {
        self.start_time = start_time;
    }

    pub(crate) fn set_space_time_duration(
        &mut self,
        id_key: Uuid,
        duration: TimeDelta,
    ) -> Result<(), CoreEditError> {
        type P = DraftTrainPathOrSpaceTime;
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
    pub(crate) fn train_paths_mut(
        &mut self,
    ) -> impl Iterator<Item = &mut DraftTrainPathOrSpaceTime> {
        self.train_paths.iter_mut()
    }
    pub(crate) fn tasks_mut(&mut self) -> impl Iterator<Item = &mut DraftTask> {
        self.tasks.iter_mut()
    }

    pub(crate) fn push_train_path(&mut self, name: String, train_type: TrainType) {
        self.train_paths
            .push(DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::new(
                name, train_type,
            )));
    }

    pub(crate) fn insert_train_path(
        &mut self,
        index: usize,
        name: String,
        train_type: TrainType,
    ) -> Result<(), CoreEditError> {
        let path = DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::new(name, train_type));

        insert(
            &mut self.train_paths,
            index,
            path,
            train_path_invalid_index_error,
        )
    }

    #[cfg(test)]
    pub(crate) fn push_train_path_default(&mut self) {
        self.train_paths.push(DraftTrainPathOrSpaceTime::TrainPath(
            DraftTrainPath::default(),
        ));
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
        let path =
            DraftTrainPathOrSpaceTime::TrainPath(DraftTrainPath::new_with_template(template));
        insert(
            &mut self.train_paths,
            index,
            path,
            train_path_invalid_index_error,
        )
    }
    pub(crate) fn push_space_time(&mut self, duration: TimeDelta) {
        self.train_paths.push(DraftTrainPathOrSpaceTime::SpaceTime {
            duration,
            id_key: Uuid::new_v4(),
        });
    }
    pub(crate) fn insert_space_time(
        &mut self,
        index: usize,
        duration: TimeDelta,
    ) -> Result<(), CoreEditError> {
        insert(
            &mut self.train_paths,
            index,
            DraftTrainPathOrSpaceTime::SpaceTime {
                duration,
                id_key: Uuid::new_v4(),
            },
            train_path_invalid_index_error,
        )
    }

    pub(crate) fn remove_train_path(&mut self, id: TrainPathId) -> Result<(), CoreEditError> {
        let old_len = self.train_paths.len();
        self.train_paths.retain(|p| match p {
            DraftTrainPathOrSpaceTime::TrainPath(path) => path.train_path_id() != id,
            DraftTrainPathOrSpaceTime::SpaceTime { .. } => true,
        });
        let new_len = self.train_paths.len();
        if new_len == old_len {
            Err(InvalidOperationError::TrainPathIdNotFound { id }.into())
        } else {
            Ok(())
        }
    }
    pub(crate) fn remove_space_time(&mut self, id_key: Uuid) -> Result<(), CoreEditError> {
        let old_len = self.train_paths.len();
        self.train_paths.retain(|p| match p {
            DraftTrainPathOrSpaceTime::TrainPath(_) => true,
            DraftTrainPathOrSpaceTime::SpaceTime {
                id_key: space_time_id,
                ..
            } => *space_time_id != id_key,
        });
        let new_len = self.train_paths.len();
        if new_len == old_len {
            Err(InvalidOperationError::SpaceTimeIdNotFound { id_key }.into())
        } else {
            Ok(())
        }
    }
    pub(crate) fn reorder_train_path_or_space_time(
        &mut self,
        from: usize,
        to: usize,
    ) -> Result<(), CoreEditError> {
        reorder(
            &mut self.train_paths,
            from,
            to,
            train_path_invalid_index_error,
        )
    }

    pub(crate) fn push_task(&mut self, title: String, element_id: Option<TimelineElementId>) {
        self.tasks.push(DraftTask::new(title, element_id));
    }

    pub(crate) fn insert_task(
        &mut self,
        index: usize,
        title: String,
        element_id: Option<TimelineElementId>,
    ) -> Result<(), CoreEditError> {
        insert(
            &mut self.tasks,
            index,
            DraftTask::new(title, element_id),
            task_invalid_index_error,
        )
    }

    #[cfg(test)]
    pub(crate) fn push_task_default(&mut self) {
        self.tasks.push(DraftTask::default());
    }

    #[cfg(test)]
    pub(crate) fn insert_task_default(&mut self, index: usize) -> Result<(), CoreEditError> {
        insert(
            &mut self.tasks,
            index,
            DraftTask::default(),
            task_invalid_index_error,
        )
    }

    pub(crate) fn remove_task(&mut self, id: TaskId) -> Result<(), CoreEditError> {
        let old_len = self.tasks.len();
        self.tasks.retain(|t| t.id() != id);
        let new_len = self.tasks.len();
        if new_len == old_len {
            Err(InvalidOperationError::TaskIdNotFound { id }.into())
        } else {
            Ok(())
        }
    }
    pub(crate) fn reorder_task(&mut self, from: usize, to: usize) -> Result<(), CoreEditError> {
        reorder(&mut self.tasks, from, to, task_invalid_index_error)
    }
}

fn train_path_invalid_index_error(len: usize, index: usize) -> CoreEditError {
    InvalidOperationError::InvalidIndexForTrainPaths { length: len, index }.into()
}

fn task_invalid_index_error(len: usize, index: usize) -> CoreEditError {
    InvalidOperationError::InvalidIndexForTasks { length: len, index }.into()
}
