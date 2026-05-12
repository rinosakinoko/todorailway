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
        new_train_dispatcher::dispatcher::TrainDispatcher,
    },
    dto::{actual::ActualDataDelta, dispatcher_snapshot::DispatcherSnapshot},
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

    pub fn restore(
        schedule: ValidatedSchedule,
        dispatcher: TrainDispatcher,
        actual: ActualData,
    ) -> Result<Self, CoreError> {
        if schedule.key() != dispatcher.schedule_key() || schedule.key() != actual.schedule_key() {
            return Err(SessionError::InconsistentScheduleKey {
                dispatcher_schedule_key: *dispatcher.schedule_key(),
                schedule_schedule_key: *schedule.key(),
                actual_schedule_key: *actual.schedule_key(),
            }
            .into());
        }
        // さらに整合性チェックを実装すること。詳しくはgithubのissueに記載。
        Ok(Self {
            session_id: DispatchSessionId::new(uuid::Uuid::new_v4()),
            dispatcher,
            schedule,
            actual,
        })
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
        req_builder.push_upsert_dispatcher_snapshot(*snapshot)?;
        req_builder.push_from_actual_data_deltas(&deltas);
        let req = req_builder.build();

        let view = CoreDispatcherView::from(snapshot.status(), &self.schedule, &self.actual)?;

        Ok((view, req))
    }

    // ## Errors
    // - task_idに対応するタスクがスケジュールに存在しない場合は、ScheduleError::TaskNotFoundエラーを返す。
    // - その他、内部状態が不正になるとエラーを返すことがある。アプリを再起動する必要あり
    pub fn complete_task(
        &mut self,
        id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        if self.schedule.find_task_from_id(id).is_none() {
            return Err(ScheduleError::TaskNotFound { task_id: id }.into());
        }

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
