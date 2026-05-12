use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    dispatch_session::dto::dispatcher_snapshot::DispatcherStatusSnapshot,
    models::id::{TimelineElementId, TrainPathId},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum DispatcherInternalStatus {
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

impl DispatcherInternalStatus {
    /// 初期状態を生成するためのコンストラクタ。BeforeDepature状態で、prev_pathはNoneに初期化される。
    pub(crate) fn new() -> Self {
        Self::BeforeDepature { prev_path_id: None }
    }

    pub(crate) fn restore(snapshot: DispatcherStatusSnapshot) -> Self {
        match snapshot {
            DispatcherStatusSnapshot::BeforeDepature { prev_path_id } => {
                Self::BeforeDepature { prev_path_id }
            }
            DispatcherStatusSnapshot::Running {
                cur_path_id,
                cur_elem_id,
                cur_elem_start,
                prev_path_id,
                prev_elem_id,
            } => Self::Running {
                cur_path_id,
                cur_elem_id,
                cur_elem_start,
                prev_path_id,
                prev_elem_id,
            },
            DispatcherStatusSnapshot::Finished => Self::Finished,
        }
    }
}

impl Default for DispatcherInternalStatus {
    fn default() -> Self {
        Self::new()
    }
}
