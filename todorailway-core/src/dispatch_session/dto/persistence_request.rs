use chrono::{DateTime, Utc};
use todorailway_types::{ScheduleKey, TaskId, TimelineElementId};

use crate::dispatch_session::{
    dto::dispatcher_snapshot::DispatcherSnapshot,
    session::{ActualData, TimelineElementActualState},
    train_dispatcher::ActualDataDelta,
};

/// App側にもDTOとして露出させる。永続化のためのリクエスト。CoreDispatcherSnapshotやCoreActualDataDeltaを永続化するための操作を保持する。毎回CoreActualData全体を保存するのは冗長なので、変更分のみを保存するための構造。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceRequest {
    schedule_key: ScheduleKey,
    ops: Vec<PersistOp>,
}

impl PersistenceRequest {
    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    pub fn ops(&self) -> &[PersistOp] {
        &self.ops
    }

    pub fn into_parts(self) -> (ScheduleKey, Vec<PersistOp>) {
        (self.schedule_key, self.ops)
    }
}

// persistenceRequestイメージ
// persist = 永続化する
// op = operation = 操作
// persistOp = 永続化のために行う操作
/// App側にもDTOとして露出させる。永続化のための操作。CoreDispatcherSnapshotやCoreActualDataDeltaを永続化するための操作を保持する。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistOp {
    InsertDispatcherSnapshot(DispatcherSnapshot),
    UpsertTimelineElementActual {
        element_id: TimelineElementId,
        elem_state: TimelineElementActualState,
    },
    UpsertTaskCompletion {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
    Full {
        snapshot: DispatcherSnapshot,
        actual: ActualData,
    },
}

/// CoreErrorではなくPersistenceErrorを返す関数を保持しているので、クレート外部に直接公開禁止。
#[derive(Debug)]
pub(crate) struct PersistenceRequestBuilder {
    schedule_key: ScheduleKey,
    ops: Vec<PersistOp>,
}

// builderだが、ループ内で使用しやすいように、メソッドチェーンは採用せず、単純に状態を更新していく形にする。
impl PersistenceRequestBuilder {
    pub(crate) fn new(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            ops: Vec::new(),
        }
    }

    pub(crate) fn push_insert_dispatcher_snapshot(&mut self, snapshot: DispatcherSnapshot) {
        self.ops.push(PersistOp::InsertDispatcherSnapshot(snapshot));
    }

    pub fn push_timeline_element_actual(
        &mut self,
        element_id: TimelineElementId,
        element_state: TimelineElementActualState,
    ) {
        type S = TimelineElementActualState;
        match element_state {
            S::SegmentRunning { segment_started_at } => {
                self.push_upsert_segment_running(element_id, segment_started_at);
            }
            S::BufferRunning {
                segment_started_at,
                buffer_started_at,
            } => {
                self.push_upsert_buffer_running(element_id, segment_started_at, buffer_started_at);
            }
            S::Finished {
                segment_started_at,
                buffer_started_at,
                ended_at,
            } => {
                self.push_upsert_timeline_element_finished(
                    element_id,
                    segment_started_at,
                    buffer_started_at,
                    ended_at,
                );
            }
        }
    }

    pub(crate) fn push_upsert_segment_running(
        &mut self,
        element_id: TimelineElementId,
        segment_started_at: DateTime<Utc>,
    ) {
        self.ops.push(PersistOp::UpsertTimelineElementActual {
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
        self.ops.push(PersistOp::UpsertTimelineElementActual {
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
        self.ops.push(PersistOp::UpsertTimelineElementActual {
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
        self.ops.push(PersistOp::UpsertTaskCompletion {
            task_id,
            completed_at,
        });
    }

    pub(crate) fn push_from_actual_data_deltas(&mut self, deltas: &[ActualDataDelta]) {
        for delta in deltas {
            type D = ActualDataDelta;
            match delta {
                D::TimelineElement {
                    element_id,
                    element_state,
                } => self.push_timeline_element_actual(*element_id, element_state.clone()),
                D::TaskCompleted {
                    task_id,
                    completed_at,
                } => self.push_upsert_task_completion(*task_id, *completed_at),
            }
        }
    }

    pub(crate) fn push_full(&mut self, snapshot: DispatcherSnapshot, actual: ActualData) {
        self.ops.push(PersistOp::Full { snapshot, actual });
    }
    pub(crate) fn build(self) -> PersistenceRequest {
        PersistenceRequest {
            schedule_key: self.schedule_key,
            ops: self.ops,
        }
    }
}
