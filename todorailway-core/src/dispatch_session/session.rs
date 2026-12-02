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
use nonempty_collections::NonEmptyIterator;
use serde::{Deserialize, Serialize};
use todorailway_types::{ScheduleKey, TaskId};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        dto::view::DispatcherView,
        error::{InvalidOperationError, SessionRestoreError},
        inspector::find_task_from_id,
        train_dispatcher::{dispatcher::TrainDispatcher, status::DispatcherInternalStatus},
        CoreDispatchError, ExecutionEvent, ExecutionEventType, ScheduleExecution,
    },
    models::{CoreModelError, Schedule, ScheduleMapping},
};

pub struct DispatchSessionResponse {
    pub view: DispatcherView,
    pub execution: ScheduleExecution,
    pub deltas: Vec<ExecutionEvent>,
}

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

#[derive(Debug)]
pub struct DispatchSession {
    session_id: DispatchSessionId,
    dispatcher: TrainDispatcher,
    schedule: Schedule,
    execution: ScheduleExecution,
}

impl DispatchSession {
    // --------------->
    // コンストラクタ
    /// ## Errors
    /// - scheduleの内容が不正な場合は、`CoreDispatchError::ValidationError`を返す。
    pub fn new(schedule: ScheduleMapping) -> Result<Self, CoreDispatchError> {
        let session_id = DispatchSessionId::new_v4();
        let schedule = Schedule::try_from(schedule).map_err(Into::<CoreModelError>::into)?;
        let dispatcher = TrainDispatcher::new(&schedule);
        let execution = ScheduleExecution::new(schedule.key(), chrono::Utc::now());
        Ok(Self {
            session_id,
            dispatcher,
            schedule,
            execution,
        })
    }

    //　整合性チェックはこの関数内に集約。その他の関数では整合性チェックを行わない。ノイズなので。
    /// ## Errors
    /// - scheduleのkeyがすべて同じでない場合は正常ではないので、`BrokenRestoreTripletError::InconsistentScheduleKey.into::<CoreDispatchError>().into::<CoreDispatchError>()`を返す。
    /// - snapshotがすでに完了済みのelem_idを保持している場合、`BrokenRestoreTripletError::SnapshotHasAlreadyFinishedTimelineElement.into::<CoreDispatchError>().into::<CoreDispatchError>()`を返す。
    /// - その他、snapshotやactualがscheduleに存在しないidを保持している場合もエラー(`BrokenRestoreTripletError::****HasBroken**Ref.into::<CoreDispatchError>().into::<CoreDispatchError>()`)。
    pub fn restore(
        schedule: ScheduleMapping,
        execution: ScheduleExecution,
    ) -> Result<Self, CoreDispatchError> {
        let schedule = Schedule::try_from(schedule).map_err(Into::<CoreModelError>::into)?;
        Self::check_key_consistency(&schedule, &execution)?;
        Self::check_execution_consistency(&schedule, &execution)?;

        Ok(Self {
            session_id: DispatchSessionId::new_v4(),
            dispatcher: TrainDispatcher::restore(&schedule, &execution),
            execution: ScheduleExecution::new(schedule.key(), chrono::Utc::now()),
            schedule,
        })
    }

    fn check_key_consistency(
        schedule: &Schedule,
        execution: &ScheduleExecution,
    ) -> Result<(), CoreDispatchError> {
        if schedule.key() != execution.schedule_key() {
            return Err(SessionRestoreError::InconsistentScheduleKey {
                schedule_key: schedule.key(),
                executuon_schedule_key: execution.schedule_key(),
            }
            .into());
        }
        Ok(())
    }

    fn check_execution_consistency(
        schedule: &Schedule,
        execution: &ScheduleExecution,
    ) -> Result<(), CoreDispatchError> {
        execution
            .events()
            .try_for_each(|event| {
                type T = ExecutionEventType;
                match event.event_type() {
                    T::SegmentStart {
                        train_path_id,
                        timeline_element_id,
                    }
                    | T::BufferStart {
                        train_path_id,
                        timeline_element_id,
                    }
                    | T::TimelineElementComplete {
                        train_path_id,
                        timeline_element_id,
                    } => schedule
                        .train_paths()
                        .find(|p| p.id() == train_path_id)
                        .ok_or(SessionRestoreError::InvalidTrainPathRef {
                            train_path_id: *train_path_id,
                        })?
                        .timeline_elements()
                        .any(|t| t.id() == timeline_element_id)
                        .ok_or(SessionRestoreError::InvalidTimelineElementRef {
                            timeline_element_id: *timeline_element_id,
                        }),
                    T::TaskComplete {
                        train_path_id,
                        timeline_element_id,
                        task_id,
                    } => {
                        schedule
                            .train_paths()
                            .find(|p| p.id() == train_path_id)
                            .ok_or(SessionRestoreError::InvalidTrainPathRef {
                                train_path_id: *train_path_id,
                            })?
                            .timeline_elements()
                            .any(|t| t.id() == timeline_element_id)
                            .ok_or(SessionRestoreError::InvalidTimelineElementRef {
                                timeline_element_id: *timeline_element_id,
                            })?;
                        schedule
                            .tasks()
                            .any(|t| t.id() == task_id)
                            .ok_or(SessionRestoreError::InvalidTaskRef { task_id: *task_id })
                    }
                    T::Resume {} | T::Pause {} | T::Cancel {} => Ok(()),
                }
            })
            .map_err(Into::into)
    }

    // コンストラクタ
    // <---------------

    // --------------->
    // ユースケースメソッド
    /// ## Errors
    /// - Finished状態でprogressを呼び出すと、`CoreDispatchError::InvalidOperation(InvalidOperationError::AlreadyFinished)`を返す。
    pub fn progress(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<DispatchSessionResponse, CoreDispatchError> {
        let deltas = self
            .dispatcher
            .progress(now, &self.schedule)?
            .iter()
            .map(|d| ExecutionEvent::from_delta(d, now))
            .collect::<Vec<_>>();
        deltas
            .clone()
            .into_iter()
            .for_each(|event| self.execution.add_event(event));

        let view = self.derive_view()?;

        Ok(DispatchSessionResponse {
            view,
            execution: self.execution.clone(),
            deltas,
        })
    }

    // ## Errors
    // 基本発生しない。もし発生したら、アプリを再起動する必要がある深刻なエラー。万が一発生する場合はCoreDispatcherView::fromから発生する。
    // - BeforeDepartureなのにNextPathがない状態ではDispatcherError::InvariantViolated
    // - dispatcherInternalStatusがscheduleにないpathやelemのidを保持していた場合、ScheduleError::TrainPathNotFoundやScheduleError::TimelineElementNotFound
    fn derive_view(&self) -> Result<DispatcherView, CoreDispatchError> {
        let view = DispatcherView::from(&self.schedule, self.dispatcher.status(), &self.execution)?;

        Ok(view)
    }

    // ## Errors
    // - その他、内部状態が不正になるとエラーを返すことがある。アプリを再起動する必要あり
    pub fn complete_task(
        &mut self,
        task_id: TaskId,
        now: DateTime<Utc>,
    ) -> Result<DispatchSessionResponse, CoreDispatchError> {
        let status = self.dispatcher.status();
        type S = DispatcherInternalStatus;
        let S::SegmentRunning {
            path_id, elem_id, ..
        } = status
        else {
            return Err(CoreDispatchError::InvalidOperation(
                InvalidOperationError::TaskCompleteNotAllowedInThisState {
                    details: "現在の状態ではタスクを完了できません".to_string(),
                },
            ));
        };

        find_task_from_id(&self.schedule, task_id).ok_or(CoreDispatchError::InvalidOperation(
            InvalidOperationError::TaskCompleteNotAllowedInThisState {
                details: "指定されたtask_idはscheduleに存在しません".to_string(),
            },
        ))?;

        let event = ExecutionEvent::new(
            now,
            ExecutionEventType::TaskComplete {
                train_path_id: *path_id,
                timeline_element_id: *elem_id,
                task_id,
            },
        );
        self.execution.add_event(event.clone());

        // taskの完了はDispatcherの状態遷移に影響しないため、snapshotは現状のまま使用可能。
        let view = DispatcherView::from(&self.schedule, self.dispatcher.status(), &self.execution)?;

        Ok(DispatchSessionResponse {
            view,
            execution: self.execution.clone(),
            deltas: vec![event],
        })
    }
    // ユースケースメソッド
    // <---------------

    // --------------->
    // ゲッター

    pub fn session_id(&self) -> &DispatchSessionId {
        &self.session_id
    }
    pub fn view(&self) -> Result<DispatcherView, CoreDispatchError> {
        DispatcherView::from(&self.schedule, self.dispatcher.status(), &self.execution)
    }
    pub fn execution(&self) -> &ScheduleExecution {
        &self.execution
    }
    pub fn schedule(&self) -> ScheduleMapping {
        self.schedule.clone().into()
    }

    pub fn schedule_key(&self) -> ScheduleKey {
        self.schedule.key()
    }

    // ゲッター
    // <---------------

    // ---------------->
    // デストラクタ
    pub fn close(self) -> (ScheduleMapping, ScheduleExecution) {
        (self.schedule.into(), self.execution)
    }
    // デストラクタ
    // <----------------
}

#[cfg(test)]
mod _test_restore;

#[cfg(test)]
mod _test_usecase;
