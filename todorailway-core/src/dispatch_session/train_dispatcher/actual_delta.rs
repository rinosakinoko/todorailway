use chrono::{DateTime, Utc};
use todorailway_types::{TaskId, TimelineElementId};

use crate::dispatch_session::{error::InvalidOperationError, session::TimelineElementActualState};

/// DispatcherとSessionの通信用
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum ActualDataDelta {
    TimelineElement {
        element_id: TimelineElementId,
        element_state: TimelineElementActualState,
    },
    TaskCompleted {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
}

impl ActualDataDelta {
    pub(crate) fn new_segment_running(
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    ) -> Self {
        Self::TimelineElement {
            element_id,
            element_state: TimelineElementActualState::SegmentRunning { segment_started_at },
        }
    }

    pub(crate) fn new_buffer_running(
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
            element_id,
            element_state: TimelineElementActualState::BufferRunning {
                segment_started_at,
                buffer_started_at,
            },
        })
    }

    pub(crate) fn new_element_finished(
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
            element_id,
            element_state: TimelineElementActualState::Finished {
                segment_started_at,
                buffer_started_at,
                ended_at,
            },
        })
    }

    pub(crate) fn new_task_completed(task_id: TaskId, completed_at: DateTime<Utc>) -> Self {
        Self::TaskCompleted {
            task_id,
            completed_at,
        }
    }
}
