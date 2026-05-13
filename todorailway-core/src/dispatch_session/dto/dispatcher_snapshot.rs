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
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        elem_start: DateTime<Utc>,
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
                path_id,
                elem_id,
                elem_start,
            } => DispatcherStatusSnapshot::Running {
                path_id,
                elem_id,
                elem_start,
            },
            DispatcherInternalStatus::Finished => DispatcherStatusSnapshot::Finished,
        }
    }
}
