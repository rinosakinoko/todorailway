use std::collections::HashMap;

use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

use crate::models::ValidatedTimeRange;

// Running,Finishedなどの状態は、DispatcherSnapshotの責任。CoreActualDataは確定事項のみを保存する。
// timeline_elementがどのpathに所属しているかの把握はscheduleの責任。
/// App側にもDTOとして露出させる。実績入出力に使用する。
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct CoreActualData {
    schedule_key: ScheduleKey,
    timeline_elements: HashMap<TimelineElementId, ValidatedTimeRange>,
    tasks_completed_at: HashMap<TaskId, DateTime<Utc>>,
}

impl CoreActualData {
    pub fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            timeline_elements: HashMap::new(),
            tasks_completed_at: HashMap::new(),
        }
    }

    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    pub fn timeline_elements(
        &self,
    ) -> impl Iterator<Item = (&TimelineElementId, &ValidatedTimeRange)> {
        self.timeline_elements.iter()
    }

    pub fn tasks_completed_at(&self) -> impl Iterator<Item = (&TaskId, &DateTime<Utc>)> {
        self.tasks_completed_at.iter()
    }

    pub fn into_parts(
        self,
    ) -> (
        ScheduleKey,
        HashMap<TimelineElementId, ValidatedTimeRange>,
        HashMap<TaskId, DateTime<Utc>>,
    ) {
        (
            self.schedule_key,
            self.timeline_elements,
            self.tasks_completed_at,
        )
    }

    pub fn upsert_timeline_element_actual(
        &mut self,
        element_id: TimelineElementId,
        range: ValidatedTimeRange,
    ) {
        self.timeline_elements.insert(element_id, range);
    }

    pub fn upsert_task_completed_at(&mut self, task_id: TaskId, completed_at: DateTime<Utc>) {
        self.tasks_completed_at.insert(task_id, completed_at);
    }

    pub(crate) fn upsert_from_deltas(&mut self, deltas: &[CoreActualDataDelta]) {
        for delta in deltas {
            match delta {
                CoreActualDataDelta::TimelineElement {
                    element_id,
                    time_range,
                } => self.upsert_timeline_element_actual(*element_id, *time_range),
                CoreActualDataDelta::TaskCompleted {
                    task_id,
                    completed_at,
                } => self.upsert_task_completed_at(*task_id, *completed_at),
            }
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum CoreActualDataDelta {
    TimelineElement {
        element_id: TimelineElementId,
        time_range: ValidatedTimeRange,
    },
    TaskCompleted {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
}
