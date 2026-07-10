use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{TimelineElementId, TrainPathId};

use crate::dispatch_session::dto::CoreDispatcherSnapshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) enum DispatcherInternalStatus {
    BeforeDeparture {
        prev_path_id: Option<TrainPathId>,
        next_path_id: TrainPathId,
    },
    SegmentRunning {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        started_at: DateTime<Utc>,
    },
    BufferRunning {
        path_id: TrainPathId,
        elem_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        started_at: DateTime<Utc>,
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
    pub(crate) fn restore(snapshot: CoreDispatcherSnapshot) -> Self {
        match snapshot {
            CoreDispatcherSnapshot::BeforeDeparture {
                prev_path_id,
                next_path_id,
                ..
            } => Self::BeforeDeparture {
                prev_path_id,
                next_path_id,
            },
            CoreDispatcherSnapshot::SegmentRunning {
                path_id,
                elem_id,
                started_at,
                ..
            } => Self::SegmentRunning {
                path_id,
                elem_id,
                started_at,
            },
            CoreDispatcherSnapshot::BufferRunning {
                path_id,
                elem_id,
                segment_started_at,
                started_at,
                ..
            } => Self::BufferRunning {
                path_id,
                elem_id,
                segment_started_at,
                started_at,
            },
            CoreDispatcherSnapshot::Finished { .. } => Self::Finished,
        }
    }
}
