use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    dispatch_session::{
        info::{
            generate_activated_elem_core_info, validated_elem_to_core_info,
            validated_path_to_core_info, validated_schedule_to_core_info,
            validated_task_to_core_info, CoreDispatcherInfo, CoreSchedueleInfo, CoreTaskInfo,
        },
        train_dispatcher::{
            before_depature::BeforeDepartureOps, running::RunningOps,
            status::DispatcherInternalStatus, stopping::StoppingOps,
        },
    },
    error::{CoreError, DispatcherError, ScheduleError},
    models::id::ScheduleKey,
    models::validated::ValidatedSchedule,
};

// ❌ アンチパターン： Dispatcher が個別の要素（Segment）の内部をいじりすぎる TrainDispatcher はあくまで「全体を俯瞰して、今どこにいるかを見つける」のが仕事。 もし「セグメントの開始時間を記録する」ロジックを Dispatcher の中に長々と書いてしまうと、Dispatcher が巨大になりすぎてしまう。 「Dispatcher は見つけ出し、更新はその対象（Segment/TrainPath）自身にやらせる」 という、責任の委譲を意識しよう。 指令員はマイクで指示を出すのが仕事であって、運転席に座って直接ブレーキを引くわけじゃないからね。

// TrainDispatcher は今、「今この瞬間の点」を完璧に捉えられるようになった。 次は、「点と点をつないで、線にする」 ロジック、つまり 「前後の要素との関係性」 を見る機能を追加してみない？
// 例えば、実績を入力する時に：
// 「前の要素が終わっていないのに、次の要素を始めていいのか？」
// 「予定より遅れているが、次の駅の到着予定はどう修正すべきか？」
// これらは TrainDispatcher が ValidatedSchedule を知っているからこそ計算できる、非常に付加価値の高いロジックだよ。

#[derive(Debug, Clone)]
pub struct TrainDispatcher {
    schedule_key: ScheduleKey,
    status: DispatcherInternalStatus,
}

impl TrainDispatcher {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn from(schedule_key: ScheduleKey) -> Self {
        Self {
            schedule_key,
            status: DispatcherInternalStatus::BeforeDepature {
                prev_train_path_id: None,
                next_train_path_id: None,
            },
        }
    }

    /// 復元
    pub fn recover(
        schedule_key: ScheduleKey,
        info: &CoreDispatcherInfo,
    ) -> Result<Self, CoreError> {
        if info.schedule().id != *schedule_key.schedule_uuid() {
            return Err(DispatcherError::CannotRecoverThisState {
                details: "schedule ID does not match".into(),
            }
            .into());
        }

        let status = match info {
            CoreDispatcherInfo::BeforeDepature {
                next_train_path, ..
            } => DispatcherInternalStatus::BeforeDepature {
                prev_train_path_id: None,
                next_train_path_id: Some(next_train_path.id),
            },
            CoreDispatcherInfo::Running {
                train_path,
                timeline_element,
                ..
            } => DispatcherInternalStatus::Running {
                current_train_path_id: train_path.id,
                current_timeline_element_id: timeline_element.id(),
                current_element_start: timeline_element.start(),
                // 復元の際は、前のpathやelementの情報はわからないので、Noneにする。Running状態でNoneな分には問題ない。
                prev_train_path_id: None,
                prev_timeline_element_id: None,
            },
            CoreDispatcherInfo::Finished { .. } => DispatcherInternalStatus::Finished {},
        };

        println!("Recovering TrainDispatcher with status: {:#?}", status);
        Ok(Self {
            schedule_key,
            status,
        })
    }

    // ----------------------
    // 運行管理系関数
    // !! Stopping状態で関数を終了しないこと。
    // ----------------------
    /// Before => Runningへ遷移
    ///
    /// ## Errors
    /// - BeforeDepature状態以外で呼び出すとエラーが発生。
    ///   - Running状態であれば、DispatcherError::PreviosElementStillRunningエラーを返す。
    ///   - Finished状態であれば、DispatcherError::AllTheTrainPathIsGoneエラーを返す。
    ///   - Stopping状態であれば、DispatcherError::NoTrainPathSetエラーを返す。
    pub fn start(
        &mut self,
        schedule: &ValidatedSchedule,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let mut before_ops = self.as_before()?;
        let (prev_path_id, next_path_id) =
            (before_ops.prev_train_path_id, before_ops.next_train_path_id);
        match (prev_path_id, next_path_id) {
            (None, None) => before_ops.activate_first_train_path(schedule),
            _ => before_ops.proceed_next_train_path(schedule)?,
        };
        self.as_stopping()?
            .activate_first_timeline_element(schedule, now)
    }
    /// Running => Runningへ遷移
    /// ただし、次のelemがなければBeforeDepatureへ遷移
    /// さらに、最後のpathが終了すればfinishedへ遷移
    /// ## Errors
    /// - Running状態以外で呼び出すとエラーが発生。
    ///   - BeforeDepature状態であれば、DispatcherError::NoTrainPathSetエラーを返す。
    ///   - Stopping状態であれば、DispatcherError::NoElementsRunningエラーを返す。
    ///   - Finished状態であれば、DispatcherError::AllTheTrainPathIsGoneエラーを返す。
    /// - また、内部に保持しているpath_idやelement_idに対応するtrain_pathやtimeline_elementがscheduleに存在しない場合は、それぞれScheduleError::TrainPathNotFoundエラーやScheduleError::TimelineElementNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub fn next(
        &mut self,
        schedule: &mut ValidatedSchedule,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        self.as_running()?
            .finish_current_active_timeline_element(schedule, now)?; // -> Stopping

        if self.count_unfinished_timeline_element_in_current_path(schedule)? > 0 {
            self.as_stopping()?
                .proceed_next_timeline_element(schedule, now)?; // -> Running/Before
            return Ok(());
        }
        //　最後のelementが終了したら、pathも終了させる
        self.as_stopping()?.finish_current_active_train_path(); // -> Before

        if self.count_unfinished_path(schedule) > 0 {
            return Ok(());
        }
        // 最後のpathが終了したら、finishedへ遷移させる
        self.transition_to_finished(); // -> Finished
        Ok(())
    }

    pub fn complete_task(
        schedule: &mut ValidatedSchedule,
        task_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let task = schedule
            .find_task_mut_from_id(task_id)
            .ok_or(DispatcherError::TaskNotFound { task_id })?;

        task.set_status_completed(now);
        Ok(())
    }

    /// 現在運行中のPathも含める
    fn count_unfinished_path(&self, schedule: &ValidatedSchedule) -> usize {
        let count = if let Some(prev_path_id) = self.status.prev_train_path_id() {
            schedule
                .train_paths()
                .skip_while(|path| *path.id() != prev_path_id)
                .skip(1) // prevの次のpathからカウントするためにskip(1)する
                .count()
        } else {
            schedule.train_paths().count()
        };
        count
    }

    /// 現在のtrain_pathの中で、未完了のelementがいくつあるか数える関数
    /// 現在運行中のElementも含める。
    ///
    /// ## Errors
    /// - StoppingまたはRunning状態でなければエラーを返す。有効なtrain_pathがないので。
    ///   - BeforeDepature状態であれば、DispatcherError::NoTrainPathSetエラーを返す。
    ///   - Finished状態であれば、DispatcherError::AllTheTrainPathIsGoneエラーを返す。
    /// - また、current_train_path_idに対応するtrain_pathがscheduleに存在しない場合は、ScheduleError::TrainPathNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    fn count_unfinished_timeline_element_in_current_path(
        &self,
        schedule: &ValidatedSchedule,
    ) -> Result<usize, CoreError> {
        // 補足情報: self.prev_timeline_element_idは、finish_current_active_train_pathが呼ばれたときにNoneにリセットされます。
        let current_path_id = self.status.require_after_depature()?;
        let train_path = schedule.find_train_path_from_id(current_path_id).ok_or(
            ScheduleError::TrainPathNotFound {
                path_id: current_path_id,
            },
        )?;
        let count = if let Some(perv_elem_id) = self.status.prev_timeline_element_id() {
            train_path
                .timeline_elements()
                .skip_while(|elem| *elem.id() != perv_elem_id)
                .skip(1) // prevの次のelementからカウントするためにskip(1)する
                .count()
        } else {
            train_path.timeline_elements().count()
        };

        Ok(count)
    }

    // -----------------------
    // データ取得
    // -----------------------

    pub fn schedule_key(&self) -> &ScheduleKey {
        &self.schedule_key
    }
    /// ## Errors
    /// - StoppingまたはRunning状態の際、運行中として保持しているpath_idやelement_idに対応するtrain_pathやtimeline_elementがscheduleに存在しない場合は、それぞれScheduleError::TrainPathNotFoundエラーやScheduleError::TimelineElementNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub fn dispatcher_core_info(
        &self,
        schedule: &ValidatedSchedule,
    ) -> Result<CoreDispatcherInfo, CoreError> {
        let schedule_info = validated_schedule_to_core_info(schedule);

        match self.status {
            DispatcherInternalStatus::BeforeDepature {
                prev_train_path_id,
                next_train_path_id,
            } => self.before_depature_to_core_dispatcher_info(
                schedule,
                schedule_info,
                prev_train_path_id,
                next_train_path_id,
            ),

            DispatcherInternalStatus::Stopping { .. } => Err(DispatcherError::DirtyRead {
                details: "Stopping状態が外部に露出しています。".into(),
            }
            .into()),

            DispatcherInternalStatus::Running {
                current_train_path_id,
                current_timeline_element_id,
                current_element_start,
                ..
            } => self.running_to_core_dispather_info(
                schedule,
                schedule_info,
                current_train_path_id,
                current_timeline_element_id,
                current_element_start,
            ),
            DispatcherInternalStatus::Finished => Ok(CoreDispatcherInfo::Finished {
                schedule: schedule_info,
            }),
        }
    }
    fn before_depature_to_core_dispatcher_info(
        &self,
        schedule: &ValidatedSchedule,
        schedule_info: CoreSchedueleInfo,
        prev_train_path_id: Option<Uuid>,
        next_train_path_id: Option<Uuid>,
    ) -> Result<CoreDispatcherInfo, CoreError> {
        let next_train_path = match (prev_train_path_id, next_train_path_id) {
            (None, None) => Some(schedule.find_first_train_path()),
            (Some(prev_id), None) => schedule.find_nth_train_path_based_on_id(prev_id, 0)?,
            (_, Some(next_path_id)) => schedule.find_train_path_from_id(next_path_id),
        }
        .map(validated_path_to_core_info)
        .ok_or(DispatcherError::DirtyRead {
            details:
                "next_train_pathが無い状態にもかかわらず、適切にFinishに状態遷移できていません。"
                    .into(),
        })?;

        let following_train_paths = schedule
            .train_paths()
            .skip_while(|p| *p.id() != next_train_path.id)
            .skip(1)
            .map(validated_path_to_core_info)
            .collect();

        Ok(CoreDispatcherInfo::BeforeDepature {
            schedule: schedule_info,
            next_train_path,
            following_train_paths,
        })
    }
    fn running_to_core_dispather_info(
        &self,
        schedule: &ValidatedSchedule,
        schedule_info: CoreSchedueleInfo,
        current_train_path_id: Uuid,
        current_timeline_element_id: Uuid,
        current_element_start: DateTime<Utc>,
    ) -> Result<CoreDispatcherInfo, CoreError> {
        let validated_path = schedule
            .find_train_path_from_id(current_train_path_id)
            .ok_or(ScheduleError::TrainPathNotFound {
                path_id: current_train_path_id,
            })?;
        let train_path = validated_path_to_core_info(validated_path);

        let validated_elem = validated_path
            .find_timeline_element_from_id(current_timeline_element_id)
            .ok_or(ScheduleError::TimelineElementNotFound {
                element_id: current_timeline_element_id,
            })?;

        let timeline_element =
            generate_activated_elem_core_info(validated_elem, current_element_start);
        let following_train_paths = schedule
            .train_paths()
            .skip_while(|p| p.id() != validated_path.id())
            .skip(1)
            .map(validated_path_to_core_info)
            .collect();

        let following_timeline_elements = validated_path
            .timeline_elements()
            .skip_while(|e| e.id() != validated_elem.id())
            .skip(1)
            .map(validated_elem_to_core_info)
            .collect();

        let mut tasks = Vec::<CoreTaskInfo>::new();

        schedule
            .tasks()
            .filter(|t| {
                t.segment_id()
                    .map(|id| *id == current_timeline_element_id)
                    .unwrap_or(false)
            })
            .map(validated_task_to_core_info)
            .for_each(|t| tasks.push(t));

        Ok(CoreDispatcherInfo::Running {
            schedule: schedule_info,
            train_path,
            following_train_paths,
            timeline_element,
            following_timeline_elements,
            tasks,
        })
    }

    pub fn pending_tasks<'a>(
        schedule: &'a ValidatedSchedule,
    ) -> impl Iterator<Item = CoreTaskInfo> + 'a {
        // 学習メモ：所有権ごと返しているのに、ライフタイムパラメーターが必要な理由。
        //schedule.pending_tasks()は、impl Iterator<Item = &ValidatedTask>を返す。これをmapでCoreTaskInfoに変換しているが、mapのクロージャーは、&ValidatedTaskを受け取ってCoreTaskInfoを返す形になっている。つまり、mapのクロージャーは、&ValidatedTaskのライフタイムに依存している。
        // このため、pending_tasks関数自体も、&scheduleのライフタイムに依存する形で、impl Iterator<Item = CoreTaskInfo> + 'aという返り値の型を指定する必要がある。
        // この関数(pending_tasks)呼び出しは、scheduleが生きている間でなければならないぞってことね。
        schedule.pending_tasks().map(validated_task_to_core_info)
    }

    ///
    /// ## Errors
    /// - Stopping状態であれば、`DispatcherError::NoTrainPathSet`エラーを返す。
    /// - Running状態であれば、`DispatcherError::PreviosElementStillRunning`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone`エラーを返す。
    pub(crate) fn as_before(&mut self) -> Result<BeforeDepartureOps<'_>, CoreError> {
        match self.status {
            DispatcherInternalStatus::BeforeDepature {
                prev_train_path_id,
                next_train_path_id,
            } => Ok(BeforeDepartureOps {
                d: self,
                prev_train_path_id,
                next_train_path_id,
            }),
            DispatcherInternalStatus::Stopping {
                current_train_path_id,
                ..
            } => Err(DispatcherError::PreviosTrainPathStillSet {
                path_id: current_train_path_id,
            }
            .into()),
            DispatcherInternalStatus::Running {
                current_timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: current_timeline_element_id,
            }
            .into()),
            DispatcherInternalStatus::Finished => {
                Err(DispatcherError::AllTheTrainPathIsGone.into())
            }
        }
    }

    /// ## Errors
    /// - BeforeDepature状態であれば、`DispatcherError::NoTrainPathSet
    /// `エラーを返す。
    /// - Running状態であれば、`DispatcherError::PreviosElementStillRunning`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone`エラーを返す。
    pub(crate) fn as_stopping(&mut self) -> Result<StoppingOps<'_>, CoreError> {
        match self.status {
            DispatcherInternalStatus::BeforeDepature { .. } => {
                Err(DispatcherError::NoTrainPathSet.into())
            }
            DispatcherInternalStatus::Stopping {
                current_train_path_id,
                prev_train_path_id,
                prev_timeline_element_id,
            } => Ok(StoppingOps {
                d: self,
                current_train_path_id,
                prev_train_path_id,
                prev_timeline_element_id,
            }),
            DispatcherInternalStatus::Running {
                current_timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: current_timeline_element_id,
            }
            .into()),
            DispatcherInternalStatus::Finished => {
                Err(DispatcherError::AllTheTrainPathIsGone.into())
            }
        }
    }
    /// ## Errors
    /// - BeforeDepature状態であれば、`DispatcherError::NoTrainPathSet`エラーを返す。
    /// - Stopping状態であれば、`DispatcherError::NoElementsRunning`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone `エラーを返す。
    pub(crate) fn as_running(&mut self) -> Result<RunningOps<'_>, CoreError> {
        match self.status {
            DispatcherInternalStatus::BeforeDepature { .. } => {
                Err(DispatcherError::NoTrainPathSet.into())
            }
            DispatcherInternalStatus::Stopping { .. } => {
                Err(DispatcherError::NoElementsRunning.into())
            }
            DispatcherInternalStatus::Running {
                current_train_path_id,
                current_timeline_element_id,
                current_element_start,
                prev_train_path_id,
                prev_timeline_element_id,
            } => Ok(RunningOps {
                d: self,
                current_train_path_id,
                current_timeline_element_id,
                current_element_start,
                prev_train_path_id,
                prev_timeline_element_id,
            }),
            DispatcherInternalStatus::Finished => {
                Err(DispatcherError::AllTheTrainPathIsGone.into())
            }
        }
    }
    pub(crate) fn transition_to_before(&mut self, prev_train_path_id: Option<Uuid>) {
        self.status = DispatcherInternalStatus::BeforeDepature {
            prev_train_path_id,
            next_train_path_id: None,
        };
    }
    pub(crate) fn transition_to_stopping(
        &mut self,
        current_train_path_id: Uuid,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    ) {
        self.status = DispatcherInternalStatus::Stopping {
            current_train_path_id,
            prev_train_path_id,
            prev_timeline_element_id,
        };
    }
    pub(crate) fn transition_to_running(
        &mut self,
        current_train_path_id: Uuid,
        current_timeline_element_id: Uuid,
        current_element_start: DateTime<Utc>,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    ) {
        self.status = DispatcherInternalStatus::Running {
            current_train_path_id,
            current_timeline_element_id,
            current_element_start,
            prev_train_path_id,
            prev_timeline_element_id,
        };
    }
    pub(crate) fn transition_to_finished(&mut self) {
        self.status = DispatcherInternalStatus::Finished;
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_1() {}
}
