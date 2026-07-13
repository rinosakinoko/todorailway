use std::collections::HashMap;

use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

// Running,Finishedなどの状態は、DispatcherSnapshotの責任。CoreActualDataは確定事項のみを保存する。
// timeline_elementがどのpathに所属しているかの把握はscheduleの責任。
/// App側にもDTOとして露出させる。実績入出力に使用する。
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ActualData {
    schedule_key: ScheduleKey,
    timeline_elements: HashMap<TimelineElementId, TimelineElementActualState>,
    tasks_completed_at: HashMap<TaskId, DateTime<Utc>>,
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum TimelineElementActualState {
    SegmentRunning {
        segment_started_at: DateTime<Utc>,
    },
    BufferRunning {
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
    },
    Finished {
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    },
}

impl ActualData {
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
    ) -> impl Iterator<Item = (&TimelineElementId, &TimelineElementActualState)> {
        self.timeline_elements.iter()
    }

    pub fn tasks_completed_at(&self) -> impl Iterator<Item = (&TaskId, &DateTime<Utc>)> {
        self.tasks_completed_at.iter()
    }

    pub fn upsert_timeline_element_actual(
        &mut self,
        element_id: TimelineElementId,
        element_state: TimelineElementActualState,
    ) {
        self.timeline_elements.insert(element_id, element_state);
    }

    pub fn upsert_segment_running_actual(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    ) {
        self.timeline_elements.insert(
            element_id,
            TimelineElementActualState::SegmentRunning { segment_started_at },
        );
    }

    pub fn upsert_buffer_running_actual(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
    ) {
        self.timeline_elements.insert(
            element_id,
            TimelineElementActualState::BufferRunning {
                segment_started_at,
                buffer_started_at,
            },
        );
    }

    pub fn upsert_finished_actual(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    ) {
        self.timeline_elements.insert(
            element_id,
            TimelineElementActualState::Finished {
                segment_started_at,
                buffer_started_at,
                ended_at,
            },
        );
    }

    pub fn upsert_task_completed_at(&mut self, task_id: TaskId, completed_at: DateTime<Utc>) {
        self.tasks_completed_at.insert(task_id, completed_at);
    }

    pub(crate) fn upsert_from_deltas(&mut self, deltas: &[ActualDataDelta]) {
        for delta in deltas {
            match delta {
                ActualDataDelta::TimelineElement {
                    element_id,
                    element_state,
                } => self.upsert_timeline_element_actual(*element_id, element_state.clone()),
                ActualDataDelta::TaskCompleted {
                    task_id,
                    completed_at,
                } => self.upsert_task_completed_at(*task_id, *completed_at),
            }
        }
    }
}

/// DispatcherとSessionの通信用
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ActualDataDelta {
    TimelineElement {
        element_id: TimelineElementId,
        element_state: TimelineElementActualState,
    },
    TaskCompleted {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
}

impl ActualDataDelta {
    pub(crate) fn new_segment_running(
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    ) -> Self {
        Self::TimelineElement {
            element_id,
            element_state: TimelineElementActualState::SegmentRunning { segment_started_at },
        }
    }

    pub(crate) fn new_buffer_running(
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
    ) -> Self {
        Self::TimelineElement {
            element_id,
            element_state: TimelineElementActualState::BufferRunning {
                segment_started_at,
                buffer_started_at,
            },
        }
    }

    pub(crate) fn new_element_finished(
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    ) -> Self {
        Self::TimelineElement {
            element_id,
            element_state: TimelineElementActualState::Finished {
                segment_started_at,
                buffer_started_at,
                ended_at,
            },
        }
    }

    pub(crate) fn new_task_completed(task_id: TaskId, completed_at: DateTime<Utc>) -> Self {
        Self::TaskCompleted {
            task_id,
            completed_at,
        }
    }
}
