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
    dispatch_session::{
        dto::{
            actual::ActualDataDelta, persistence_request::PersistenceRequestBuilder, ActualData,
            CoreDispatcherView, DispatcherSnapshot, DispatcherStatusSnapshot, PersistenceRequest,
        },
        train_dispatcher::dispatcher::TrainDispatcher,
    },
    error::{ScheduleError, SessionError},
    models::{id::TaskId, validated::ValidatedSchedule, RawSchedule},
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
    /// - scheduleのkeyがすべて同じでない場合は正常ではないので、`SessionError::InconsistentScheduleKey.into::<CoreError>()`を返す。
    /// - snapshotがすでに完了済みのelem_idを保持している場合、`SessionError::InconsistentSnapshotAndActual.into::<CoreError>()`を返す。
    /// - その他、snapshotやactualがscheduleに存在しないidを保持している場合もエラー(`ScheduleError::****NotFound.into::<CoreError>()`)。
    pub fn restore(
        schedule: ValidatedSchedule,
        snapshot: DispatcherSnapshot,
        actual: ActualData,
    ) -> Result<Self, CoreError> {
        Self::check_key_consistency(&schedule, &snapshot, &actual)?;
        Self::check_snapshot_consistency(&schedule, &snapshot)?;
        Self::check_actual_consistency(&schedule, &actual)?;
        Self::check_snapshot_and_actual_consistency(&snapshot, &actual)?;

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

    fn check_snapshot_and_actual_consistency(
        snapshot: &DispatcherSnapshot,
        actual: &ActualData,
    ) -> Result<(), CoreError> {
        let DispatcherStatusSnapshot::Running { elem_id, .. } = *snapshot.status() else {
            return Ok(());
        };

        let snapshot_has_already_finished_elem =
            actual.timeline_elements().any(|t| *t.0 == elem_id);

        if snapshot_has_already_finished_elem {
            Err(
                SessionError::InconsistentSnapshotAndActual {
                details: "snapshotはRunningでelem_idを保持しているのに、actualはそのelem_idの実績を保持している、つまり完了済みとして記録しています。".to_string(),
            }.into())
        } else {
            Ok(())
        }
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
    pub fn dispatcher_snapshot(&self) -> DispatcherSnapshot {
        self.dispatcher.snapshot()
    }

    pub fn actual_data(&self) -> &ActualData {
        &self.actual
    }

    pub fn session_id(&self) -> &DispatchSessionId {
        &self.session_id
    }
    // ゲッター
    // <---------------

    // ---------------->
    // デストラクタ
    pub fn into_restore_triplet(self) -> (RawSchedule, DispatcherSnapshot, ActualData) {
        (
            self.schedule.into(),
            self.dispatcher.snapshot(),
            self.actual,
        )
    }
    // デストラクタ
    // <----------------
}

#[cfg(test)]
mod restore_tests {
    use chrono::{Duration, Utc};
    use uuid::Uuid;

    use crate::{
        dispatch_session::{
            dto::{ActualData, DispatcherSnapshot, DispatcherStatusSnapshot},
            train_dispatcher::status::DispatcherInternalStatus,
            CoreDispatchSession,
        },
        error::{ScheduleError, SessionError},
        models::{
            ScheduleKey, TaskId, TimelineElementId, TrainPathId, ValidatedSchedule,
            ValidatedTimeRange,
        },
        test_fixture::{
            disp_session_triplet::triplet_after,
            raw::{
                schedule_1path_2elem_set_2tasks_each_seg,
                schedule_2path_each_1elem_set_2tasks_each_seg,
            },
        },
        CoreError,
    };

    fn snapshot_with_wrong_key(snapshot: DispatcherSnapshot) -> DispatcherSnapshot {
        let status = match *snapshot.status() {
            DispatcherStatusSnapshot::BeforeDepature { prev_path_id } => {
                DispatcherInternalStatus::BeforeDepature { prev_path_id }
            }
            DispatcherStatusSnapshot::Running {
                path_id,
                elem_id,
                elem_start,
            } => DispatcherInternalStatus::Running {
                path_id,
                elem_id,
                elem_start,
            },
            DispatcherStatusSnapshot::Finished => DispatcherInternalStatus::Finished,
        };

        let key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);
        DispatcherSnapshot::new(key, status)
    }

    fn actual_with_wrong_key(actual: ActualData) -> ActualData {
        let key = ScheduleKey::from_raw_parts(Uuid::new_v4(), 1);
        let mut wrong_actual = ActualData::new(key);
        actual
            .tasks_completed_at()
            .for_each(|t| wrong_actual.upsert_task_completed_at(*t.0, *t.1));
        actual
            .timeline_elements()
            .for_each(|e| wrong_actual.upsert_timeline_element_actual(*e.0, *e.1));
        wrong_actual
    }

    #[test]
    fn inconsistent_schedule_key_in_snapshot_restore_fail() {
        let raw = schedule_1path_2elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) =
            triplet_after(raw, |session| session.start(chrono::Utc::now()));

        let wrong_snapshot = snapshot_with_wrong_key(snapshot);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            wrong_snapshot,
            actual.clone(),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::SessionError(SessionError::InconsistentScheduleKey { .. })
        ));
    }
    #[test]
    fn inconsistent_schedule_key_in_actual_restore_fail() {
        let raw = schedule_1path_2elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) =
            triplet_after(raw, |session| session.start(chrono::Utc::now()));

        let wrong_actual = actual_with_wrong_key(actual);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            snapshot,
            wrong_actual,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::SessionError(SessionError::InconsistentScheduleKey { .. })
        ));
    }

    #[test]
    fn inconsistent_schedule_key_in_both_snapshot_and_actual_restore_fail() {
        let raw = schedule_1path_2elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) =
            triplet_after(raw, |session| session.start(chrono::Utc::now()));
        let wrong_snapshot = snapshot_with_wrong_key(snapshot);
        let wrong_actual = actual_with_wrong_key(actual);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            wrong_snapshot,
            wrong_actual,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::SessionError(SessionError::InconsistentScheduleKey { .. })
        ));
    }

    #[test]
    fn consistent_schedule_key_restore_succeeds() {
        let raw = schedule_1path_2elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) =
            triplet_after(raw, |session| session.start(chrono::Utc::now()));

        let session = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            snapshot,
            actual,
        );
        assert!(session.is_ok());
    }

    fn snapshot_with_wrong_prev_path_id_at_before_depature(
        snapshot: DispatcherSnapshot,
    ) -> DispatcherSnapshot {
        let status = match *snapshot.status() {
            DispatcherStatusSnapshot::BeforeDepature { .. } => {
                DispatcherInternalStatus::BeforeDepature {
                    prev_path_id: Some(TrainPathId::new(Uuid::new_v4())),
                }
            }
            _ => panic!("snapshotの状態がBeforeDepatureではありません。"),
        };

        DispatcherSnapshot::new(*snapshot.schedule_key(), status)
    }
    fn snapshot_with_wrong_path_id_at_running(snapshot: DispatcherSnapshot) -> DispatcherSnapshot {
        let status = match *snapshot.status() {
            DispatcherStatusSnapshot::Running {
                elem_id,
                elem_start,
                ..
            } => DispatcherInternalStatus::Running {
                path_id: TrainPathId::new(Uuid::new_v4()),
                elem_id,
                elem_start,
            },
            _ => panic!("snapshotの状態がBeforeDepatureではありません。"),
        };

        DispatcherSnapshot::new(*snapshot.schedule_key(), status)
    }
    fn snapshot_with_wrong_elem_id_at_running(snapshot: DispatcherSnapshot) -> DispatcherSnapshot {
        let status = match *snapshot.status() {
            DispatcherStatusSnapshot::Running {
                path_id,
                elem_start,
                ..
            } => DispatcherInternalStatus::Running {
                path_id,
                elem_id: TimelineElementId::new(Uuid::new_v4()),
                elem_start,
            },
            _ => panic!("snapshotの状態がBeforeDepatureではありません。"),
        };

        DispatcherSnapshot::new(*snapshot.schedule_key(), status)
    }

    fn actual_with_wrong_task_id(actual: &mut ActualData) {
        actual.upsert_task_completed_at(TaskId::new(Uuid::new_v4()), Utc::now());
    }

    fn actual_with_wrong_elem_id(actual: &mut ActualData) {
        actual.upsert_timeline_element_actual(
            TimelineElementId::new(Uuid::new_v4()),
            ValidatedTimeRange::new(Utc::now(), Utc::now() + Duration::minutes(5)).unwrap(),
        );
    }

    #[test]
    fn inconsistent_prev_path_id_in_snapshot_at_before_depature_restore_fail() {
        let raw = schedule_2path_each_1elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) = triplet_after(raw, |session| {
            session.start(chrono::Utc::now())?; // 最初のsegへ
            session.next(chrono::Utc::now())?; // 最初のbufへ
            session.next(chrono::Utc::now()) // 次のpathのbeforeDepatureへ
        });

        let wrong_snapshot = snapshot_with_wrong_prev_path_id_at_before_depature(snapshot);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            wrong_snapshot,
            actual.clone(),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::ScheduleError(ScheduleError::TrainPathNotFound { .. })
        ));
    }

    #[test]
    fn inconsistent_path_id_in_snapshot_at_running_restore_fail() {
        let raw = schedule_1path_2elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) =
            triplet_after(raw, |session| session.start(chrono::Utc::now()));

        let wrong_snapshot = snapshot_with_wrong_path_id_at_running(snapshot);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            wrong_snapshot,
            actual.clone(),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::ScheduleError(ScheduleError::TrainPathNotFound { .. })
        ));
    }

    #[test]
    fn inconsistent_elem_id_in_snapshot_at_running_restore_fail() {
        let raw = schedule_1path_2elem_set_2tasks_each_seg();
        let (schedule, snapshot, actual) =
            triplet_after(raw, |session| session.start(chrono::Utc::now()));

        let wrong_snapshot = snapshot_with_wrong_elem_id_at_running(snapshot);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            wrong_snapshot,
            actual.clone(),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::ScheduleError(ScheduleError::TimelineElementNotFound { .. })
        ));
    }

    #[test]
    fn inconsistent_task_id_in_actual_restore_fail() {
        let raw = schedule_2path_each_1elem_set_2tasks_each_seg();
        let (schedule, snapshot, mut actual) = triplet_after(raw, |session| {
            session.start(chrono::Utc::now())?; // 最初のsegへ
            session.next(chrono::Utc::now())?; // 最初のbufへ
            session.next(chrono::Utc::now()) // 次のpathのbeforeDepatureへ
        });
        actual_with_wrong_task_id(&mut actual);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            snapshot,
            actual,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::ScheduleError(ScheduleError::TaskNotFound { .. })
        ));
    }

    #[test]
    fn inconsistent_elem_id_in_actual_restore_fail() {
        let raw = schedule_2path_each_1elem_set_2tasks_each_seg();
        let (schedule, snapshot, mut actual) = triplet_after(raw, |session| {
            session.start(chrono::Utc::now())?; // 最初のsegへ
            session.next(chrono::Utc::now())?; // 最初のbufへ
            session.next(chrono::Utc::now()) // 次のpathのbeforeDepatureへ
        });

        actual_with_wrong_elem_id(&mut actual);

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            snapshot,
            actual,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::ScheduleError(ScheduleError::TimelineElementNotFound { .. })
        ));
    }

    #[test]
    fn already_finished_elem_id_in_snapshot_restore_fail() {
        let raw = schedule_2path_each_1elem_set_2tasks_each_seg();
        let (schedule, mut snapshot, actual) = triplet_after(raw, |session| {
            session.start(chrono::Utc::now())?; // 最初のsegへ
            session.next(chrono::Utc::now()) // 最初のbufへ
        });

        let finished_elem_id = actual.timeline_elements().next().unwrap().0;

        snapshot = match *snapshot.status() {
            DispatcherStatusSnapshot::Running {
                path_id,
                elem_id: _,
                elem_start,
            } => DispatcherSnapshot::new(
                *snapshot.schedule_key(),
                DispatcherInternalStatus::Running {
                    path_id,
                    elem_id: *finished_elem_id,
                    elem_start,
                },
            ),
            _ => panic!("snapshotの状態がRunningではありません。"),
        };

        let err = CoreDispatchSession::restore(
            ValidatedSchedule::try_from(schedule).unwrap(),
            snapshot,
            actual,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            CoreError::SessionError(SessionError::InconsistentSnapshotAndActual { .. })
        ));
    }
}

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
    fn start_after_new_succeeds() {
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
    fn next_after_start_succeeds() {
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
