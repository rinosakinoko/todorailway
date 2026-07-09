//! # CoreDispatchSession
//! ## Overview
//! schedule, dispatcher, actualの3つの要素を保持する構造体。これらは密接に関連しているため、1つの構造体でまとめて管理する。
//! scheduleは不変で、dispatcherとactualは状態遷移に伴って変化していく。これらの要素をまとめて管理することで、状態遷移のロジックをCoreDispatchSession内に集約できる。
//! CoreDispatchSessionは、ユースケース層から呼び出される。ユースケース層は、CoreDispatchSessionのメソッドを呼び出すことで、状態遷移を行い、その結果得られるCoreDispatcherViewとCorePersistenceRequestを受け取る。
// !
// ! ## Error
//! - 主に発生するのは`DispatcherError::CommandIsNotSupportedInThisState.into::<CoreDispatchError>()`。内部状態に応じて対応していないコマンド呼び出し時に発生。発生条件等は各メソッドのドキュメント参照。
//! - また、復元時にschedule,snapshot,actualの内容が不整合な場合は、その内容に応じたエラーを発生させる。発生条件等は`restore`メソッドのドキュメント参照。
//! - それ以外のエラーが発生した場合は、内部状態が不正になっているのでアプリの再起動を推奨。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use todorailway_types::{ScheduleKey, TaskId};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        dto::{
            actual::CoreActualDataDelta, persistence_request::CorePersistenceRequestBuilder,
            CoreActualData, CoreDispatcherSnapshot, CoreDispatcherView, CorePersistenceRequest,
        },
        error::BrokenRestoreTripletError,
        inspect_schedule::{
            find_task_from_id, find_timeline_element_from_id,
            find_timeline_element_from_id_in_schedule, find_train_path_from_id,
        },
        train_dispatcher::dispatcher::TrainDispatcher,
        CoreDispatchError,
    },
    models::{Schedule, ScheduleMapping},
};

pub type CoreDispatchSessionResponse = (CoreDispatcherView, CorePersistenceRequest);

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct DispatchSessionId(Uuid);
impl DispatchSessionId {
    pub fn new_v4() -> Self {
        Self(Uuid::new_v4())
    }

    pub fn from_uuid(id: Uuid) -> Self {
        Self(id)
    }

    pub fn as_uuid(&self) -> &Uuid {
        &self.0
    }
}

#[derive(Debug, Clone)]
pub struct CoreRestoreTriplet {
    pub schedule: ScheduleMapping,
    pub snapshot: CoreDispatcherSnapshot,
    pub actual: CoreActualData,
}

#[derive(Debug)]
pub struct CoreDispatchSession {
    session_id: DispatchSessionId,
    dispatcher: TrainDispatcher,
    schedule: Schedule,
    actual: CoreActualData,
}

impl CoreDispatchSession {
    // --------------->
    // コンストラクタ
    /// ## Errors
    /// - scheduleの内容が不正な場合は、`CoreDispatchError::ValidationError`を返す。
    pub fn new(schedule: ScheduleMapping) -> Result<Self, CoreDispatchError> {
        let session_id = DispatchSessionId::new_v4();
        let schedule = Schedule::try_from(schedule)?;
        let dispatcher = TrainDispatcher::new(*schedule.key());
        let actual = CoreActualData::new(*schedule.key());
        Ok(Self {
            session_id,
            dispatcher,
            schedule,
            actual,
        })
    }

    //　整合性チェックはこの関数内に集約。その他の関数では整合性チェックを行わない。ノイズなので。
    /// ## Errors
    /// - scheduleのkeyがすべて同じでない場合は正常ではないので、`BrokenRestoreTripletError::InconsistentScheduleKey.into::<CoreDispatchError>().into::<CoreDispatchError>()`を返す。
    /// - snapshotがすでに完了済みのelem_idを保持している場合、`BrokenRestoreTripletError::SnapshotHasAlreadyFinishedTimelineElement.into::<CoreDispatchError>().into::<CoreDispatchError>()`を返す。
    /// - その他、snapshotやactualがscheduleに存在しないidを保持している場合もエラー(`BrokenRestoreTripletError::****HasBroken**Ref.into::<CoreDispatchError>().into::<CoreDispatchError>()`)。
    pub fn restore(triplet: CoreRestoreTriplet) -> Result<Self, CoreDispatchError> {
        let schedule = Schedule::try_from(triplet.schedule)?;
        Self::check_key_consistency(&schedule, &triplet.snapshot, &triplet.actual)?;
        Self::check_snapshot_consistency(&schedule, &triplet.snapshot)?;
        Self::check_actual_consistency(&schedule, &triplet.actual)?;
        Self::check_snapshot_and_actual_consistency(&triplet.snapshot, &triplet.actual)?;

        Ok(Self {
            session_id: DispatchSessionId::new_v4(),
            dispatcher: TrainDispatcher::restore(triplet.snapshot),
            schedule,
            actual: triplet.actual,
        })
    }

    fn check_key_consistency(
        schedule: &Schedule,
        snapshot: &CoreDispatcherSnapshot,
        actual: &CoreActualData,
    ) -> Result<(), CoreDispatchError> {
        if schedule.key() != snapshot.schedule_key() || schedule.key() != actual.schedule_key() {
            return Err(BrokenRestoreTripletError::InconsistentScheduleKey {
                dispatcher_schedule_key: *snapshot.schedule_key(),
                schedule_schedule_key: *schedule.key(),
                actual_schedule_key: *actual.schedule_key(),
            }
            .into());
        }
        Ok(())
    }

    fn check_snapshot_consistency(
        schedule: &Schedule,
        snapshot: &CoreDispatcherSnapshot,
    ) -> Result<(), CoreDispatchError> {
        match *snapshot {
            CoreDispatcherSnapshot::BeforeDeparture { prev_path_id, .. } => {
                if let Some(prev_path_id) = prev_path_id {
                    if find_train_path_from_id(schedule, prev_path_id).is_none() {
                        return Err(BrokenRestoreTripletError::SnapshotHasBrokenTrainPathIdRef {
                            path_id: prev_path_id,
                        }
                        .into());
                    }
                }
            }
            CoreDispatcherSnapshot::Running {
                path_id, elem_id, ..
            } => {
                let cur_path = find_train_path_from_id(schedule, path_id).ok_or(
                    BrokenRestoreTripletError::SnapshotHasBrokenTrainPathIdRef { path_id },
                )?;

                find_timeline_element_from_id(cur_path, elem_id).ok_or(
                    BrokenRestoreTripletError::SnapshotHasBrokenTimelineElementIdRef {
                        element_id: elem_id,
                    },
                )?;
            }
            CoreDispatcherSnapshot::Finished { .. } => {}
        }
        Ok(())
    }

    fn check_actual_consistency(
        schedule: &Schedule,
        actual: &CoreActualData,
    ) -> Result<(), CoreDispatchError> {
        for (id, _) in actual.tasks_completed_at() {
            if find_task_from_id(schedule, *id).is_none() {
                return Err(
                    BrokenRestoreTripletError::CoreActualDataHasBrokenTaskIdRef { task_id: *id }
                        .into(),
                );
            }
        }
        for (id, _) in actual.timeline_elements() {
            if find_timeline_element_from_id_in_schedule(schedule, *id).is_none() {
                return Err(
                    BrokenRestoreTripletError::CoreActualDataHasBrokenTimelineElementIdRef {
                        element_id: *id,
                    }
                    .into(),
                );
            }
        }
        Ok(())
    }

    fn check_snapshot_and_actual_consistency(
        snapshot: &CoreDispatcherSnapshot,
        actual: &CoreActualData,
    ) -> Result<(), CoreDispatchError> {
        let CoreDispatcherSnapshot::Running { elem_id, .. } = *snapshot else {
            return Ok(());
        };

        let snapshot_has_already_finished_elem =
            actual.timeline_elements().any(|t| *t.0 == elem_id);

        if snapshot_has_already_finished_elem {
            Err(
                BrokenRestoreTripletError::SnapshotHasAlreadyFinishedTimelineElement {
                    element_id: elem_id,
                }
                .into(),
            )
        } else {
            Ok(())
        }
    }

    // コンストラクタ
    // <---------------

    // --------------->
    // ユースケースメソッド
    /// ## Errors
    /// - BeforeDeparture以外の状態で呼び出すと、`DispatcherError::CommandIsNotSupportedInThisState.into::<CoreDispatchError>()`を返す。
    /// - それ以外のエラーが返ってきたら、深刻なエラーなのでアプリを再起動
    pub fn start(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<CoreDispatchSessionResponse, CoreDispatchError> {
        let (snapshot, deltas) = self.dispatcher.start(now, &self.schedule)?;
        self.actual.upsert_from_deltas(&deltas);
        self.derive_view_req_tuple(&snapshot, &deltas)
    }

    /// ## Errors
    /// - Running以外の状態で呼び出すと、`DispatcherError::CommandIsNotSupportedInThisState.into::<CoreDispatchError>()`を返す。
    /// - それ以外のエラーが返ってきたら、深刻なエラーなのでアプリを再起動。
    pub fn next(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<CoreDispatchSessionResponse, CoreDispatchError> {
        let (snapshot, deltas) = self.dispatcher.next(now, &self.schedule)?;
        self.actual.upsert_from_deltas(&deltas);
        self.derive_view_req_tuple(&snapshot, &deltas)
    }

    // ## Errors
    // 基本発生しない。もし発生したら、アプリを再起動する必要がある深刻なエラー。万が一発生する場合はCoreDispatcherView::fromから発生する。
    // - BeforeDepartureなのにNextPathがない状態ではDispatcherError::InvariantViolated
    // - dispatcherInternalStatusがscheduleにないpathやelemのidを保持していた場合、ScheduleError::TrainPathNotFoundやScheduleError::TimelineElementNotFound
    fn derive_view_req_tuple(
        &self,
        snapshot: &CoreDispatcherSnapshot,
        deltas: &[CoreActualDataDelta],
    ) -> Result<CoreDispatchSessionResponse, CoreDispatchError> {
        let mut req_builder = CorePersistenceRequestBuilder::new(*self.schedule.key());
        req_builder.push_insert_dispatcher_snapshot(*snapshot);
        req_builder.push_from_actual_data_deltas(deltas);
        let req = req_builder.build();

        let view = CoreDispatcherView::from(snapshot, &self.schedule, &self.actual)?;

        Ok((view, req))
    }

    // ## Errors
    // - その他、内部状態が不正になるとエラーを返すことがある。アプリを再起動する必要あり
    pub fn complete_task(
        &mut self,
        id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<CoreDispatchSessionResponse, CoreDispatchError> {
        self.actual.upsert_task_completed_at(id, now);

        let mut req_builder = CorePersistenceRequestBuilder::new(*self.schedule.key());
        req_builder.push_upsert_task_completion(id, now);
        let req = req_builder.build();

        // taskの完了はDispatcherの状態遷移に影響しないため、snapshotは現状のまま使用可能。
        let view =
            CoreDispatcherView::from(&self.dispatcher.snapshot(), &self.schedule, &self.actual)?;

        Ok((view, req))
    }
    // ユースケースメソッド
    // <---------------

    // --------------->
    // ゲッター
    pub fn dispatcher_snapshot(&self) -> CoreDispatcherSnapshot {
        self.dispatcher.snapshot()
    }

    pub fn actual_data(&self) -> &CoreActualData {
        &self.actual
    }

    pub fn session_id(&self) -> &DispatchSessionId {
        &self.session_id
    }
    pub fn view(&self) -> Result<CoreDispatcherView, CoreDispatchError> {
        CoreDispatcherView::from(&self.dispatcher.snapshot(), &self.schedule, &self.actual)
            .map_err(Into::into)
    }

    pub fn schedule_key(&self) -> ScheduleKey {
        *self.schedule.key()
    }

    // ゲッター
    // <---------------

    // ---------------->
    // デストラクタ
    pub fn close(self) -> CorePersistenceRequest {
        let schedule_key = *self.schedule.key();
        let triplet = self.into_restore_triplet();

        let mut builder = CorePersistenceRequestBuilder::new(schedule_key);
        builder.push_full(triplet.snapshot, triplet.actual);
        builder.build()
    }

    pub fn into_restore_triplet(self) -> CoreRestoreTriplet {
        CoreRestoreTriplet {
            schedule: self.schedule.into(),
            snapshot: self.dispatcher.snapshot(),
            actual: self.actual,
        }
    }
    // デストラクタ
    // <----------------
}

#[cfg(test)]
mod restore_tests;

#[cfg(test)]
mod usecase_tests;
