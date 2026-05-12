use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        dto::{
            actual::ActualData,
            persistence_request::{PersistenceRequest, PersistenceRequestBuilder},
            CoreDispatcherView,
        },
        train_dispatcher::dispatcher::TrainDispatcher,
    },
    dto::{
        actual::ActualDataDelta,
        dispatcher_snapshot::{DispatcherSnapshot, DispatcherStatusSnapshot},
    },
    error::{ScheduleError, SessionError},
    models::{id::TaskId, validated::ValidatedSchedule},
    CoreError,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DispatchSessionId(Uuid);
impl DispatchSessionId {
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug)]
pub struct CoreDispatchSession {
    session_id: DispatchSessionId,
    dispatcher: TrainDispatcher,
    schedule: ValidatedSchedule,
    actual: ActualData,
}

impl CoreDispatchSession {
    // --------------->
    // コンストラクタ
    pub fn new(schedule: ValidatedSchedule) -> Self {
        let session_id = DispatchSessionId::new(uuid::Uuid::new_v4());
        let dispatcher = TrainDispatcher::new(*schedule.key());
        let actual = ActualData::new(*schedule.key());
        Self {
            session_id,
            dispatcher,
            schedule,
            actual,
        }
    }

    //　整合性チェックはこの関数内に集約。その他の関数では整合性チェックを行わない。ノイズなので。
    /// ## Errors
    /// - scheduleのkeyがすべて同じでない場合は正常ではないので、エラーを返す。
    /// - その他、snapshotやactualがscheduleに存在しないidを保持している場合もエラー。
    pub fn restore(
        schedule: ValidatedSchedule,
        snapshot: DispatcherSnapshot,
        actual: ActualData,
    ) -> Result<Self, CoreError> {
        Self::check_key_consistency(&schedule, &snapshot, &actual)?;
        Self::check_snapshot_consistency(&schedule, &snapshot)?;
        Self::check_actual_consistency(&schedule, &actual)?;

        Ok(Self {
            session_id: DispatchSessionId::new(uuid::Uuid::new_v4()),
            dispatcher: TrainDispatcher::restore(snapshot),
            schedule,
            actual,
        })
    }

    fn check_key_consistency(
        schedule: &ValidatedSchedule,
        snapshot: &DispatcherSnapshot,
        actual: &ActualData,
    ) -> Result<(), SessionError> {
        if schedule.key() != snapshot.schedule_key() || schedule.key() != actual.schedule_key() {
            return Err(SessionError::InconsistentScheduleKey {
                dispatcher_schedule_key: *snapshot.schedule_key(),
                schedule_schedule_key: *schedule.key(),
                actual_schedule_key: *actual.schedule_key(),
            });
        }
        Ok(())
    }

    fn check_snapshot_consistency(
        schedule: &ValidatedSchedule,
        snapshot: &DispatcherSnapshot,
    ) -> Result<(), CoreError> {
        match *snapshot.status() {
            DispatcherStatusSnapshot::BeforeDepature { prev_path_id } => {
                if let Some(prev_path_id) = prev_path_id {
                    if schedule.find_train_path_from_id(prev_path_id).is_none() {
                        return Err(ScheduleError::TrainPathNotFound {
                            path_id: prev_path_id,
                        }
                        .into());
                    }
                }
            }
            DispatcherStatusSnapshot::Running {
                cur_path_id,
                cur_elem_id,
                prev_path_id,
                prev_elem_id,
                ..
            } => {
                let cur_path = schedule.find_train_path_from_id(cur_path_id).ok_or(
                    ScheduleError::TrainPathNotFound {
                        path_id: cur_path_id,
                    },
                )?;

                cur_path.find_timeline_element_from_id(cur_elem_id).ok_or(
                    ScheduleError::TimelineElementNotFound {
                        element_id: cur_elem_id,
                    },
                )?;

                if let Some(prev_path_id) = prev_path_id {
                    if schedule.find_train_path_from_id(prev_path_id).is_none() {
                        return Err(ScheduleError::TrainPathNotFound {
                            path_id: prev_path_id,
                        }
                        .into());
                    }
                }

                if let Some(prev_elem_id) = prev_elem_id {
                    cur_path.find_timeline_element_from_id(prev_elem_id).ok_or(
                        ScheduleError::TimelineElementNotFound {
                            element_id: prev_elem_id,
                        },
                    )?;
                }
            }
            DispatcherStatusSnapshot::Finished => {}
        }
        Ok(())
    }

    fn check_actual_consistency(
        schedule: &ValidatedSchedule,
        actual: &ActualData,
    ) -> Result<(), CoreError> {
        for (id, _) in actual.tasks_completed_at() {
            if schedule.find_task_from_id(*id).is_none() {
                return Err(ScheduleError::TaskNotFound { task_id: *id }.into());
            }
        }
        for (id, _) in actual.timeline_elements() {
            if schedule.find_timeline_element_from_id(*id).is_none() {
                return Err(ScheduleError::TimelineElementNotFound { element_id: *id }.into());
            }
        }
        Ok(())
    }

    // コンストラクタ
    // <---------------

    // --------------->
    // ユースケースメソッド
    pub fn start(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        let (snapshot, deltas) = self.dispatcher.start(now, &self.schedule)?;
        self.actual.upsert_from_deltas(&deltas);
        self.derive_view_req_tuple(&snapshot, &deltas)
    }

    pub fn next(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        let (snapshot, deltas) = self.dispatcher.next(now, &self.schedule)?;
        self.actual.upsert_from_deltas(&deltas);
        self.derive_view_req_tuple(&snapshot, &deltas)
    }

    fn derive_view_req_tuple(
        &self,
        snapshot: &DispatcherSnapshot,
        deltas: &[ActualDataDelta],
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        let mut req_builder = PersistenceRequestBuilder::new(*self.schedule.key());
        req_builder.push_upsert_dispatcher_snapshot(*snapshot);
        req_builder.push_from_actual_data_deltas(deltas);
        let req = req_builder.build();

        let view = CoreDispatcherView::from(snapshot.status(), &self.schedule, &self.actual)?;

        Ok((view, req))
    }

    // ## Errors
    // - その他、内部状態が不正になるとエラーを返すことがある。アプリを再起動する必要あり
    pub fn complete_task(
        &mut self,
        id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        self.actual.upsert_task_completed_at(id, now);

        let mut req_builder = PersistenceRequestBuilder::new(*self.schedule.key());
        req_builder.push_upsert_task_completion(id, now);
        let req = req_builder.build();

        let view = CoreDispatcherView::from(
            self.dispatcher.snapshot().status(),
            &self.schedule,
            &self.actual,
        )?;

        Ok((view, req))
    }
    // ユースケースメソッド
    // <---------------

    // --------------->
    // ゲッター
    pub fn session_id(&self) -> &DispatchSessionId {
        &self.session_id
    }

    // ゲッター
    // <---------------
}
