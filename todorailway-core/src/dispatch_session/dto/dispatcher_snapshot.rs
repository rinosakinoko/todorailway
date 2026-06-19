use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{ScheduleKey, TimelineElementId, TrainPathId};

use crate::dispatch_session::train_dispatcher::status::DispatcherInternalStatus;

/// App側にもDTOとして露出させる。Dispatcherの状態を保存するためのスナップショット。主にDispatchSesionの復元に使用する。
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CoreDispatcherSnapshot {
    BeforeDeparture {
        schedule_key: ScheduleKey,
        prev_path_id: Option<TrainPathId>,
    },
    Running {
        schedule_key: ScheduleKey,
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        elem_start: DateTime<Utc>,
    },
    Finished {
        schedule_key: ScheduleKey,
    },
}

impl CoreDispatcherSnapshot {
    pub(crate) fn from(schedule_key: ScheduleKey, status: DispatcherInternalStatus) -> Self {
        match status {
            DispatcherInternalStatus::BeforeDeparture { prev_path_id } => Self::BeforeDeparture {
                schedule_key,
                prev_path_id,
            },
            DispatcherInternalStatus::Running {
                path_id,
                elem_id,
                elem_start,
            } => Self::Running {
                schedule_key,
                path_id,
                elem_id,
                elem_start,
            },
            DispatcherInternalStatus::Finished => Self::Finished { schedule_key },
        }
    }

    pub fn schedule_key(&self) -> &ScheduleKey {
        match self {
            CoreDispatcherSnapshot::BeforeDeparture { schedule_key, .. } => schedule_key,
            CoreDispatcherSnapshot::Running { schedule_key, .. } => schedule_key,
            CoreDispatcherSnapshot::Finished { schedule_key } => schedule_key,
        }
    }
}
