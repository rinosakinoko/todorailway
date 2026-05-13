//! # CoreDispatchSession
//! ## Overview
//! schedule, dispatcher, actualの3つの要素を保持する構造体。これらは密接に関連しているため、1つの構造体でまとめて管理する。
//! scheduleは不変で、dispatcherとactualは状態遷移に伴って変化していく。これらの要素をまとめて管理することで、状態遷移のロジックをCoreDispatchSession内に集約できる。
//! CoreDispatchSessionは、ユースケース層から呼び出される。ユースケース層は、CoreDispatchSessionのメソッドを呼び出すことで、状態遷移を行い、その結果得られるCoreDispatcherViewとPersistenceRequestを受け取る。
// !
// ! ## Error
//! - 主に発生するのは`DispatcherError::CommandIsNotSupportedInThisState.into::<CoreError>()`。内部状態に応じて対応していないコマンド呼び出し時に発生。発生条件等は各メソッドのドキュメント参照。
//! - また、復元時にschedule,snapshot,actualの内容が不整合な場合は、その内容に応じたエラーを発生させる。発生条件等は`restore`メソッドのドキュメント参照。
//! - それ以外のエラーが発生した場合は、内部状態が不正になっているのでアプリの再起動を推奨。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    dispatch_session::dto::{
        actual::ActualDataDelta, persistence_request::PersistenceRequestBuilder, ActualData,
        CoreDispatcherView, DispatcherSnapshot, DispatcherStatusSnapshot, PersistenceRequest,
    },
    dispatch_session::train_dispatcher::dispatcher::TrainDispatcher,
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
    /// ゼロからクリーンな状態で初期化するため整合性チェックは不要。よってエラーは返さない。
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
                path_id, elem_id, ..
            } => {
                let cur_path = schedule
                    .find_train_path_from_id(path_id)
                    .ok_or(ScheduleError::TrainPathNotFound { path_id })?;

                cur_path.find_timeline_element_from_id(elem_id).ok_or(
                    ScheduleError::TimelineElementNotFound {
                        element_id: elem_id,
                    },
                )?;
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
    /// ## Errors
    /// - BeforeDepature以外の状態で呼び出すと、`DispatcherError::CommandIsNotSupportedInThisState.into::<CoreError>()`を返す。
    /// - それ以外のエラーが返ってきたら、深刻なエラーなのでアプリを再起動
    pub fn start(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        let (snapshot, deltas) = self.dispatcher.start(now, &self.schedule)?;
        self.actual.upsert_from_deltas(&deltas);
        self.derive_view_req_tuple(&snapshot, &deltas)
    }

    /// ## Errors
    /// - Running以外の状態で呼び出すと、`DispatcherError::CommandIsNotSupportedInThisState.into::<CoreError>()`を返す。
    /// - それ以外のエラーが返ってきたら、深刻なエラーなのでアプリを再起動。
    pub fn next(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(CoreDispatcherView, PersistenceRequest), CoreError> {
        let (snapshot, deltas) = self.dispatcher.next(now, &self.schedule)?;
        self.actual.upsert_from_deltas(&deltas);
        self.derive_view_req_tuple(&snapshot, &deltas)
    }

    // ## Errors
    // 基本発生しない。もし発生したら、アプリを再起動する必要がある深刻なエラー。万が一発生する場合はCoreDispatcherView::fromから発生する。
    // - BeforeDepatureなのにNextPathがない状態ではDispatcherError::InvariantViolated
    // - dispatcherInternalStatusがscheduleにないpathやelemのidを保持していた場合、ScheduleError::TrainPathNotFoundやScheduleError::TimelineElementNotFound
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

        // taskの完了はDispatcherの状態遷移に影響しないため、snapshotは現状のまま使用可能。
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

#[cfg(test)]
mod restore_tests {}

#[cfg(test)]
mod usecase_tests {
    use chrono::Utc;

    use crate::{
        dispatch_session::{dto::PersistOp, CoreDispatchSession},
        error::DispatcherError,
        models::ValidatedSchedule,
        test_fixture::raw::schedule_1path_2elem_set,
        CoreError,
    };
    fn setup_session() -> CoreDispatchSession {
        let schedule = ValidatedSchedule::try_from(schedule_1path_2elem_set()).unwrap();
        CoreDispatchSession::new(schedule)
    }

    #[test]
    fn start_after_new_ok() {
        let mut session = setup_session();
        let (_, req) = session.start(Utc::now()).unwrap();

        // start後のreqはsnapshotの保存が1件含まれるのみ。
        assert_eq!(req.ops().len(), 1);
        assert!(matches!(
            req.ops().first(),
            Some(PersistOp::UpsertDispatcherSnapshot(_))
        ));
    }

    #[test]
    fn next_after_start_ok() {
        let mut session = setup_session();
        let _ = session.start(Utc::now()).unwrap();
        let (_, req) = session.next(Utc::now()).unwrap();

        // next後のreqはsnapshotの保存と、直前のtimelineElementのactualの保存が合計2件含まれる。順不同
        assert_eq!(req.ops().len(), 2);
        assert!(req
            .ops()
            .iter()
            .any(|op| matches!(op, PersistOp::UpsertDispatcherSnapshot(_))));
        assert!(req
            .ops()
            .iter()
            .any(|op| { matches!(op, PersistOp::UpsertTimelineElementActual { .. }) }));
    }

    #[test]
    fn double_start_after_new_fail() {
        let mut session = setup_session();
        let _ = session.start(Utc::now()).unwrap();
        let err = session.start(Utc::now()).unwrap_err();

        assert!(matches!(
            err,
            CoreError::DispatcherError(DispatcherError::CommandIsNotSupportedInThisState)
        ));
    }

    #[test]
    fn next_after_new_fail() {
        let mut session = setup_session();
        let err = session.next(Utc::now()).unwrap_err();

        assert!(matches!(
            err,
            CoreError::DispatcherError(DispatcherError::CommandIsNotSupportedInThisState)
        ));
    }
}
