use chrono::{DateTime, Utc};

use crate::{
    dispatch_session::train_dispatcher::status::DispatcherInternalStatus,
    models::id::{ScheduleKey, TimelineElementId, TrainPathId},
};

/// App側にもDTOとして露出させる。Dispatcherの状態を保存するためのスナップショット。主にDispatchSesionの復元に使用する。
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

    pub fn into_status(self) -> DispatcherStatusSnapshot {
        self.status
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub enum DispatcherStatusSnapshot {
    BeforeDepature {
        prev_path_id: Option<TrainPathId>,
    },
    Running {
        cur_path_id: TrainPathId,
        cur_elem_id: TimelineElementId,
        cur_elem_start: DateTime<Utc>,
        prev_path_id: Option<TrainPathId>,
        prev_elem_id: Option<TimelineElementId>,
    },
    Finished,
}

impl From<DispatcherInternalStatus> for DispatcherStatusSnapshot {
    fn from(internal_status: DispatcherInternalStatus) -> Self {
        match internal_status {
            DispatcherInternalStatus::BeforeDepature { prev_path_id } => {
                DispatcherStatusSnapshot::BeforeDepature { prev_path_id }
            }
            DispatcherInternalStatus::Running {
                cur_path_id,
                cur_elem_id,
                cur_elem_start,
                prev_path_id,
                prev_elem_id,
            } => DispatcherStatusSnapshot::Running {
                cur_path_id,
                cur_elem_id,
                cur_elem_start,
                prev_path_id,
                prev_elem_id,
            },
            DispatcherInternalStatus::Finished => DispatcherStatusSnapshot::Finished,
        }
    }
}
