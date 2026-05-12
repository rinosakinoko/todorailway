use chrono::{DateTime, Utc};

use crate::{
    dispatch_session::info::dispatcher_snapshot::DispatcherSnapshot,
    error::PersistenceError,
    info::actual::ActualDataDelta,
    models::{
        id::{ScheduleKey, TaskId, TimelineElementId},
        validated::ValidatedTimeRange,
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersistenceRequest {
    schedule_key: ScheduleKey,
    ops: Vec<PersistOp>,
}

impl PersistenceRequest {
    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }

    // 空なら保存しない、件数でログ、先頭だけ確認等の操作を行いやすいようにあえてIteratorではなくスライスで返す。不変参照なので壊れない。
    pub fn ops(&self) -> &[PersistOp] {
        &self.ops
    }
}

// persistenceRequestイメージ
// persist = 永続化する
// op = operation = 操作
// persistOp = 永続化のために行う操作
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersistOp {
    UpsertDispatcherSnapshot(DispatcherSnapshot),
    UpsertTimelineElementActual {
        element_id: TimelineElementId,
        range: ValidatedTimeRange,
    },
    UpsertTaskCompletion {
        task_id: TaskId,
        completed_at: DateTime<Utc>,
    },
    DeleteTaskCompletion {
        task_id: TaskId,
    }, // MVP外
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

    /// ## Errors
    /// - `snapshot`の`schedule_key`がこのビルダーの`schedule_key`と異なる場合、状態異常なので`PersistenceError::BuilderReceivedInvalidScheduleKey`エラーを返す。。
    pub(crate) fn push_upsert_dispatcher_snapshot(
        &mut self,
        snapshot: DispatcherSnapshot,
    ) -> Result<(), PersistenceError> {
        if snapshot.schedule_key() != &self.schedule_key {
            return Err(PersistenceError::BuilderReceivedInvalidScheduleKey {
                expected: self.schedule_key,
                received: *snapshot.schedule_key(),
            });
        }
        self.ops.push(PersistOp::UpsertDispatcherSnapshot(snapshot));

        Ok(())
    }

    pub(crate) fn push_upsert_timeline_element_actual(
        &mut self,
        element_id: TimelineElementId,
        range: ValidatedTimeRange,
    ) {
        self.ops
            .push(PersistOp::UpsertTimelineElementActual { element_id, range });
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

    pub(crate) fn push_delete_task_completion(&mut self, task_id: TaskId) {
        self.ops.push(PersistOp::DeleteTaskCompletion { task_id });
    }

    pub(crate) fn push_from_actual_data_deltas(&mut self, deltas: &[ActualDataDelta]) {
        for delta in deltas {
            match delta {
                ActualDataDelta::TimelineElement { element_id, range } => {
                    self.push_upsert_timeline_element_actual(*element_id, *range)
                }
                ActualDataDelta::TaskCompleted {
                    task_id,
                    completed_at,
                } => self.push_upsert_task_completion(*task_id, *completed_at),
            }
        }
    }
    pub(crate) fn build(self) -> PersistenceRequest {
        PersistenceRequest {
            schedule_key: self.schedule_key,
            ops: self.ops,
        }
    }
}
