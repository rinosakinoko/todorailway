use std::fmt::Display;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TimelineElementId, TrainPathId};

use crate::dispatch_session::dto::CoreDispatcherSnapshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum DispatcherInternalStatus {
    BeforeDeparture {
        prev_path_id: Option<TrainPathId>,
    },
    Running {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        elem_start: DateTime<Utc>,
    },
    Finished,
}

impl DispatcherInternalStatus {
    /// 初期状態を生成するためのコンストラクタ。BeforeDeparture状態で、prev_pathはNoneに初期化される。
    pub(crate) fn new() -> Self {
        Self::BeforeDeparture { prev_path_id: None }
    }

    pub(crate) fn restore(snapshot: CoreDispatcherSnapshot) -> Self {
        match snapshot {
            CoreDispatcherSnapshot::BeforeDeparture { prev_path_id, .. } => {
                Self::BeforeDeparture { prev_path_id }
            }
            CoreDispatcherSnapshot::Running {
                path_id,
                elem_id,
                elem_start,
                ..
            } => Self::Running {
                path_id,
                elem_id,
                elem_start,
            },
            CoreDispatcherSnapshot::Finished { .. } => Self::Finished,
        }
    }
}

impl Default for DispatcherInternalStatus {
    fn default() -> Self {
        Self::new()
    }
}
