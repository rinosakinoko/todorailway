use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::models::id::{TimelineElementId, TrainPathId};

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
    pub fn new() -> Self {
        Self::BeforeDepature { prev_path_id: None }
    }
}

impl Default for DispatcherInternalStatus {
    fn default() -> Self {
        Self::new()
    }
}
