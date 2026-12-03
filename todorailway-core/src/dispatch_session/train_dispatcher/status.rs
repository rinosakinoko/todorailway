use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TimelineElementId, TrainPathId};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum DispatcherInternalStatus {
    BeforeDeparture {
        prev_path_id: Option<TrainPathId>,
        next_path_id: TrainPathId,
    },
    SegmentRunning {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    },
    BufferRunning {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
    },
    Finished,
}

impl DispatcherInternalStatus {
    pub(crate) fn new(next_path_id: TrainPathId) -> Self {
        Self::BeforeDeparture {
            prev_path_id: None,
            next_path_id,
        }
    }
}
