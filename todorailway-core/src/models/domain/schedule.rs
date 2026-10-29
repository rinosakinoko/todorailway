use chrono::{DateTime, Utc};
use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::ScheduleKey;

use crate::models::{
    checked_mapping::CheckedScheduleMapping,
    domain::{task::Task, time::PositiveTimeDelta, train_path::TrainPath},
    CoreRestoreError, ScheduleMapping, ScheduleView,
};

#[derive(Debug, Clone)]
pub(crate) struct Schedule {
    key: ScheduleKey,
    name: String,
    note: Option<String>,
    is_archived: bool,
    start_time: DateTime<Utc>,
    train_paths: NEVec<TrainPath>,
    tasks: Vec<Task>,
    cached_duration: PositiveTimeDelta,
}

impl Schedule {
    pub(crate) fn key(&self) -> &ScheduleKey {
        &self.key
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn train_paths(&self) -> Iter<'_, TrainPath> {
        self.train_paths.nonempty_iter()
    }

    pub(crate) fn tasks(&self) -> impl Iterator<Item = &Task> {
        self.tasks.iter()
    }
}

impl From<CheckedScheduleMapping> for Schedule {
    fn from(schedule: CheckedScheduleMapping) -> Self {
        Self {
            key: schedule.key,
            name: schedule.name,
            note: schedule.note,
            is_archived: schedule.is_archived,
            start_time: schedule.start_time,
            train_paths: schedule
                .train_paths
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            tasks: schedule.tasks.into_iter().map(Into::into).collect(),
            cached_duration: schedule.cached_duration,
        }
    }
}

impl From<Schedule> for ScheduleMapping {
    fn from(value: Schedule) -> Self {
        Self {
            key: value.key,
            name: value.name,
            note: value.note,
            is_archived: value.is_archived,
            start_time: value.start_time,
            train_paths: value
                .train_paths
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            tasks: value.tasks.into_iter().map(Into::into).collect(),
            cached_duration: value.cached_duration.as_time_delta(),
        }
    }
}

impl From<Schedule> for ScheduleView {
    fn from(value: Schedule) -> Self {
        Self {
            key: value.key,
            name: value.name,
            note: value.note,
            is_archived: value.is_archived,
            start_time: value.start_time,
            train_paths: value
                .train_paths
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            tasks: value.tasks.into_iter().map(Into::into).collect(),
            cached_duration: value.cached_duration.as_time_delta(),
        }
    }
}

impl TryFrom<ScheduleMapping> for Schedule {
    type Error = CoreRestoreError;

    fn try_from(schedule: ScheduleMapping) -> Result<Self, Self::Error> {
        let train_paths = {
            let paths: Vec<_> = schedule
                .train_paths
                .into_iter()
                .map(TryFrom::try_from)
                .collect::<Result<Vec<_>, _>>()?;

            NEVec::try_from_vec(paths).ok_or(CoreRestoreError::EmptySchedule)?
        };

        let tasks = {
            let elem_ids = train_paths
                .iter()
                .flat_map(|tp: &TrainPath| tp.timeline_elements())
                .map(|tl| *tl.id())
                .collect::<Vec<_>>();

            schedule
                .tasks
                .into_iter()
                .map(|tm| {
                    let id_is_valid = tm
                        .element_id
                        .map(|e_id| elem_ids.contains(&e_id))
                        .unwrap_or(true); // そもそも持ってないならvalidとみなす
                    if !id_is_valid {
                        return Err(CoreRestoreError::InvalidElementIdInTask {
                            details: format!(
                                "Task has invalid element id: {}",
                                tm.element_id
                                    .map(|e| e.to_string())
                                    .unwrap_or_else(|| "None".to_string())
                            ),
                        });
                    }
                    TryFrom::try_from(tm)
                })
                .collect::<Result<Vec<_>, _>>()?
        };

        let cached_duration = PositiveTimeDelta::new(schedule.cached_duration).ok_or(
            CoreRestoreError::NotPositiveTimeDelta {
                details: "Cached duration in schedule must be positive".into(),
            },
        )?;

        Ok(Self {
            key: schedule.key,
            name: schedule.name,
            note: schedule.note,
            is_archived: schedule.is_archived,
            start_time: schedule.start_time,
            train_paths,
            tasks,
            cached_duration,
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeDelta, TimeZone};
    use todorailway_types::{TaskId, TimelineElementId, TrainPathId};
    use uuid::Uuid;

    use crate::models::{TaskMapping, TimelineElementMapping, TrainPathMapping};

    use super::*;
    fn base_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap()
    }

    #[test]
    fn restore_fails_on_empty_schedule() {
        // given
        let schedule_mapping = ScheduleMapping {
            key: ScheduleKey::from_raw_parts(Uuid::new_v4(), 1),
            name: "Test Schedule".to_string(),
            note: Some("This is a test schedule.".to_string()),
            is_archived: false,
            start_time: base_time(),
            train_paths: vec![], // empty train paths
            tasks: vec![],
            cached_duration: TimeDelta::seconds(0),
        };

        // when
        let schedule: Result<Schedule, _> = schedule_mapping.try_into();

        // then
        assert!(matches!(schedule, Err(CoreRestoreError::EmptySchedule)));
    }

    #[test]
    fn restore_fails_on_invalid_task_element_id() {
        // given
        let schedule_mapping = ScheduleMapping {
            key: ScheduleKey::from_raw_parts(Uuid::new_v4(), 1),
            name: "Test Schedule".to_string(),
            note: Some("This is a test schedule.".to_string()),
            is_archived: false,
            start_time: base_time(),
            train_paths: vec![TrainPathMapping {
                id: TrainPathId::new_v4(),
                name: "Test Train Path".to_string(),
                train_type: todorailway_types::TrainType::Local,
                timeline_elements: vec![TimelineElementMapping {
                    id: TimelineElementId::new_v4(),
                    name: "Test Timeline Element".to_string(),
                    note: Some("This is a test timeline element.".to_string()),
                    segment: TimeDelta::seconds(600),
                    buffer: TimeDelta::seconds(300),
                }],
                interval_from_previous: None,
                cached_duration: TimeDelta::seconds(900),
                cached_start_time: base_time(),
            }],
            tasks: vec![TaskMapping {
                id: TaskId::new_v4(),
                title: "Test Task".to_string(),
                note: Some("This is a test task.".to_string()),
                element_id: Some(TimelineElementId::new_v4()), // invalid element id
            }],
            cached_duration: TimeDelta::seconds(900),
        };

        // when
        let schedule_result: Result<Schedule, _> = schedule_mapping.try_into();

        // then
        assert!(matches!(
            schedule_result,
            Err(CoreRestoreError::InvalidElementIdInTask { .. })
        ));
    }

    #[test]
    fn converted_is_equal_to_original() {
        // given
        let schedule_mapping = ScheduleMapping {
            key: ScheduleKey::from_raw_parts(Uuid::new_v4(), 1),
            name: "Test Schedule".to_string(),
            note: Some("This is a test schedule.".to_string()),
            is_archived: false,
            start_time: chrono::Utc::now(),
            train_paths: vec![TrainPathMapping {
                id: TrainPathId::new_v4(),
                name: "Test Train Path".to_string(),
                train_type: todorailway_types::TrainType::Local,
                timeline_elements: vec![TimelineElementMapping {
                    id: TimelineElementId::new_v4(),
                    name: "Test Timeline Element".to_string(),
                    note: Some("This is a test timeline element.".to_string()),
                    segment: TimeDelta::seconds(600),
                    buffer: TimeDelta::seconds(300),
                }],
                interval_from_previous: None,
                cached_duration: TimeDelta::seconds(900),
                cached_start_time: base_time(),
            }],
            tasks: vec![],
            cached_duration: TimeDelta::seconds(900),
        };

        // when
        let schedule: Schedule = schedule_mapping.clone().try_into().unwrap();

        // then
        let converted_mapping: ScheduleMapping = schedule.into();
        assert_eq!(schedule_mapping, converted_mapping);
    }
}
