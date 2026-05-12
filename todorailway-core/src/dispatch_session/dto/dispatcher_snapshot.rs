use chrono::{DateTime, Utc};

use crate::{
    dispatch_session::new_train_dispatcher::status::DispatcherInternalStatus,
    models::id::{ScheduleKey, TimelineElementId, TrainPathId},
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct DispatcherSnapshot {
    schedule_key: ScheduleKey,
    status: DispatcherStatusSnapshot,
}

impl DispatcherSnapshot {
    pub(crate) fn new(schedule_key: ScheduleKey, status: DispatcherInternalStatus) -> Self {
        Self {
            schedule_key,
            status: status.into(),
        }
    }

    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    pub fn status(&self) -> &DispatcherStatusSnapshot {
        &self.status
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum DispatcherStatusSnapshot {
    BeforeDepature {
        prev_train_path_id: Option<TrainPathId>,
    },
    Running {
        current_train_path_id: TrainPathId,
        current_timeline_element_id: TimelineElementId,
        current_element_start: DateTime<Utc>,
        prev_train_path_id: Option<TrainPathId>,
        prev_timeline_element_id: Option<TimelineElementId>,
    },
    Finished,
}

impl From<DispatcherInternalStatus> for DispatcherStatusSnapshot {
    fn from(internal_status: DispatcherInternalStatus) -> Self {
        match internal_status {
            DispatcherInternalStatus::BeforeDepature { prev_path_id } => {
                DispatcherStatusSnapshot::BeforeDepature {
                    prev_train_path_id: prev_path_id,
                }
            }
            DispatcherInternalStatus::Running {
                cur_path_id,
                cur_elem_id,
                cur_elem_start,
                prev_path_id,
                prev_elem_id,
            } => DispatcherStatusSnapshot::Running {
                current_train_path_id: cur_path_id,
                current_timeline_element_id: cur_elem_id,
                current_element_start: cur_elem_start,
                prev_train_path_id: prev_path_id,
                prev_timeline_element_id: prev_elem_id,
            },
            DispatcherInternalStatus::Finished => DispatcherStatusSnapshot::Finished,
        }
    }
}
