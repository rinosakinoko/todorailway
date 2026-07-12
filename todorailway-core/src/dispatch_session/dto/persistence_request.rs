use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

use crate::dispatch_session::dto::{
    actual::CoreActualDataDelta, dispatcher_snapshot::CoreDispatcherSnapshot, CoreActualData,
};

/// App側にもDTOとして露出させる。永続化のためのリクエスト。CoreDispatcherSnapshotやCoreActualDataDeltaを永続化するための操作を保持する。毎回CoreActualData全体を保存するのは冗長なので、変更分のみを保存するための構造。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorePersistenceRequest {
    schedule_key: ScheduleKey,
    ops: Vec<CorePersistOp>,
}

impl CorePersistenceRequest {
    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    pub fn ops(&self) -> &[CorePersistOp] {
        &self.ops
    }

    pub fn into_parts(self) -> (ScheduleKey, Vec<CorePersistOp>) {
        (self.schedule_key, self.ops)
    }
}

// persistenceRequestイメージ
// persist = 永続化する
// op = operation = 操作
// persistOp = 永続化のために行う操作
/// App側にもDTOとして露出させる。永続化のための操作。CoreDispatcherSnapshotやCoreActualDataDeltaを永続化するための操作を保持する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CorePersistOp {
    InsertCoreDispatcherSnapshot(CoreDispatcherSnapshot),
    UpsertTimelineElementActual {
        element_id: TimelineElementId,
        elem_state: TimelineElementActualState,
    },
    UpsertTaskCompletion {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
    Full {
        snapshot: CoreDispatcherSnapshot,
        actual: CoreActualData,
    },
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TimelineElementActualState {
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

/// CoreErrorではなくPersistenceErrorを返す関数を保持しているので、クレート外部に直接公開禁止。
#[derive(Debug)]
pub(crate) struct CorePersistenceRequestBuilder {
    schedule_key: ScheduleKey,
    ops: Vec<CorePersistOp>,
}

// builderだが、ループ内で使用しやすいように、メソッドチェーンは採用せず、単純に状態を更新していく形にする。
impl CorePersistenceRequestBuilder {
    pub(crate) fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            ops: Vec::new(),
        }
    }

    pub(crate) fn push_insert_dispatcher_snapshot(&mut self, snapshot: CoreDispatcherSnapshot) {
        self.ops
            .push(CorePersistOp::InsertCoreDispatcherSnapshot(snapshot));
    }

    pub(crate) fn push_upsert_segment_running(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    ) {
        self.ops.push(CorePersistOp::UpsertTimelineElementActual {
            element_id,
            elem_state: TimelineElementActualState::SegmentRunning { segment_started_at },
        });
    }

    pub(crate) fn push_upsert_buffer_running(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
    ) {
        self.ops.push(CorePersistOp::UpsertTimelineElementActual {
            element_id,
            elem_state: TimelineElementActualState::BufferRunning {
                segment_started_at,
                buffer_started_at,
            },
        });
    }

    pub(crate) fn push_upsert_timeline_element_finished(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
        buffer_started_at: DateTime<Utc>,
        ended_at: DateTime<Utc>,
    ) {
        self.ops.push(CorePersistOp::UpsertTimelineElementActual {
            element_id,
            elem_state: TimelineElementActualState::Finished {
                segment_started_at,
                buffer_started_at,
                ended_at,
            },
        });
    }

    pub(crate) fn push_upsert_task_completion(
        &mut self,
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    ) {
        self.ops.push(CorePersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        });
    }

    pub(crate) fn push_from_actual_data_deltas(&mut self, deltas: &[CoreActualDataDelta]) {
        for delta in deltas {
            match delta {
                CoreActualDataDelta::TimelineElement {
                    element_id,
                    segment_started_at,
                    buffer_started_at,
                    ended_at,
                } => self.push_upsert_timeline_element_actual(
                    *element_id,
                    *segment_started_at,
                    *buffer_started_at,
                    *ended_at,
                ),
                CoreActualDataDelta::TaskCompleted {
                    task_id,
                    completed_at,
                } => self.push_upsert_task_completion(*task_id, *completed_at),
            }
        }
    }

    pub(crate) fn push_full(&mut self, snapshot: CoreDispatcherSnapshot, actual: CoreActualData) {
        self.ops.push(CorePersistOp::Full { snapshot, actual });
    }
    pub(crate) fn build(self) -> CorePersistenceRequest {
        CorePersistenceRequest {
            schedule_key: self.schedule_key,
            ops: self.ops,
        }
    }
}
