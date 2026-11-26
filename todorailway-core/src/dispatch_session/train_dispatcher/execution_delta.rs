use chrono::{DateTime, Utc};
use todorailway_types::{TimelineElementId, TrainPathId};

use crate::dispatch_session::error::InvalidOperationError;

/// DispatcherとSessionの通信用
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ExecutionDelta {
    TimelineElement {
        train_path_id: TrainPathId,
        element_id: TimelineElementId,
        element_state: ExecutionTimelineElementState,
    },
}

impl ExecutionDelta {
    pub(crate) fn new_segment_running(
        train_path_id: TrainPathId,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    ) -> Self {
        Self::TimelineElement {
            train_path_id,
            element_id,
            element_state: ExecutionTimelineElementState::SegmentRunning { segment_started_at },
        }
    }

    pub(crate) fn new_buffer_running(
        train_path_id: TrainPathId,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
    ) -> Result<Self, InvalidOperationError> {
        // 差分0は一応あり得るので、segment_started_atとbuffer_started_atが同じ場合は許容する。
        if segment_started_at > buffer_started_at {
            return Err(InvalidOperationError::TimeConsistencyViolation {
                details: format!(
                    "segment_started_at ({}) is after buffer_started_at ({})",
                    segment_started_at, buffer_started_at
                ),
            });
        }
        Ok(Self::TimelineElement {
            train_path_id,
            element_id,
            element_state: ExecutionTimelineElementState::BufferRunning {
                segment_started_at,
                buffer_started_at,
            },
        })
    }

    pub(crate) fn new_element_finished(
        train_path_id: TrainPathId,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    ) -> Result<Self, InvalidOperationError> {
        if segment_started_at > buffer_started_at || buffer_started_at > ended_at {
            return Err(InvalidOperationError::TimeConsistencyViolation {
                details: format!(
                    "segment_started_at ({}) is after buffer_started_at ({}) or buffer_started_at ({}) is after ended_at ({})",
                    segment_started_at, buffer_started_at, buffer_started_at, ended_at
                ),
            });
        }
        Ok(Self::TimelineElement {
            train_path_id,
            element_id,
            element_state: ExecutionTimelineElementState::Finished {
                segment_started_at,
                buffer_started_at,
                ended_at,
            },
        })
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ExecutionTimelineElementState {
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
