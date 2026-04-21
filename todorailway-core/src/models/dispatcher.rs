use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    dispatcher_info::CoreNextTimelineElementInfo,
    error::{CoreError, DispatcherError, ScheduleError},
    models::{
        dispatcher_info::{
            CoreDispatcherInfo, CoreSchedueleInfo, CoreTaskInfo, CoreTimelineElementInfo,
            CoreTrainPathInfo,
        },
        validated::{ValidatedSchedule, ValidatedTimelineElement},
    },
    validated::ValidatedTask,
};

mod before_depature;
mod running;
mod stopping;

use before_depature::BeforeDepartureOps;
use running::RunningOps;
use stopping::StoppingOps;

// ❌ アンチパターン： Dispatcher が個別の要素（Segment）の内部をいじりすぎる TrainDispatcher はあくまで「全体を俯瞰して、今どこにいるかを見つける」のが仕事。 もし「セグメントの開始時間を記録する」ロジックを Dispatcher の中に長々と書いてしまうと、Dispatcher が巨大になりすぎてしまう。 「Dispatcher は見つけ出し、更新はその対象（Segment/TrainPath）自身にやらせる」 という、責任の委譲を意識しよう。 指令員はマイクで指示を出すのが仕事であって、運転席に座って直接ブレーキを引くわけじゃないからね。

// TrainDispatcher は今、「今この瞬間の点」を完璧に捉えられるようになった。 次は、「点と点をつないで、線にする」 ロジック、つまり 「前後の要素との関係性」 を見る機能を追加してみない？
// 例えば、実績を入力する時に：
// 「前の要素が終わっていないのに、次の要素を始めていいのか？」
// 「予定より遅れているが、次の駅の到着予定はどう修正すべきか？」
// これらは TrainDispatcher が ValidatedSchedule を知っているからこそ計算できる、非常に付加価値の高いロジックだよ。

#[derive(Debug, Clone)]
pub struct TrainDispatcher {
    schedule: ValidatedSchedule,
    active_train_status: ActiveTrainStatus,
}

impl TrainDispatcher {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn from(schedule: &ValidatedSchedule) -> Self {
        Self {
            schedule: schedule.clone(),
            active_train_status: ActiveTrainStatus::BeforeDepature {
                prev_train_path_id: None,
            },
        }
    }

    /// 復元
    /// 復元できるのはRunning状態のみ。BeforeDepatureやFinished状態は復元できない。
    pub fn recover(
        schedule: &ValidatedSchedule,
        info: &CoreDispatcherInfo,
    ) -> Result<Self, CoreError> {
        // 学習メモ：let-else文。パターンにマッチしない場合に早期リターンしたい時などに便利！
        let CoreDispatcherInfo::Running {
            schedule: schedule_info,
            timeline_element,
            train_path,
            ..
        } = info
        else {
            return Err(DispatcherError::CannotRecoverThisState {
                details: "BeforeDepatureまたはFinished状態は復元できません。".into(),
            }
            .into());
        };

        if schedule.id() != &schedule_info.id {
            return Err(DispatcherError::CannotRecoverThisState {
                details: "schedule ID does not match".into(),
            }
            .into());
        }

        Ok(Self {
            schedule: schedule.clone(),
            active_train_status: ActiveTrainStatus::Running {
                current_train_path_id: train_path.id,
                current_timeline_element_id: timeline_element.id(),
                current_element_start: timeline_element.start(),
                // 復元の際は、前のpathやelementの情報はわからないので、Noneにする。Running状態でNoneな分には問題ない。
                prev_train_path_id: None,
                prev_timeline_element_id: None,
            },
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
    pub fn start(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        if self.as_before()?.prev_train_path_id.is_some() {
            self.as_before()?.proceed_next_train_path()?;
        } else {
            self.as_before()?.activate_first_train_path();
        };
        self.as_stopping()?.activate_first_timeline_element(now)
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
    pub fn next(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        self.as_running()?
            .finish_current_active_timeline_element(now)?; // -> Stopping

        if self.count_unfinished_timeline_element_in_current_path()? > 0 {
            self.as_stopping()?.proceed_next_timeline_element(now)?; // -> Running/Before
            return Ok(());
        }
        //　最後のelementが終了したら、pathも終了させる
        self.as_stopping()?.finish_current_active_train_path(); // -> Before

        if self.count_unfinished_path() > 0 {
            return Ok(());
        }
        // 最後のpathが終了したら、finishedへ遷移させる
        self.transition_to_finished(); // -> Finished
        Ok(())
    }

    pub fn complete_task(&mut self, task_id: Uuid, now: DateTime<Utc>) -> Result<(), CoreError> {
        let task = self
            .schedule
            .find_task_mut_from_id(task_id)
            .ok_or(DispatcherError::TaskNotFound { task_id })?;

        task.set_status_completed(now);
        Ok(())
    }

    /// 現在運行中のPathも含める
    fn count_unfinished_path(&self) -> usize {
        let count = if let Some(prev_path_id) = self.active_train_status.prev_train_path_id() {
            self.schedule
                .train_paths()
                .skip_while(|path| *path.id() != prev_path_id)
                .skip(1) // prevの次のpathからカウントするためにskip(1)する
                .count()
        } else {
            self.schedule.train_paths().count()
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
    fn count_unfinished_timeline_element_in_current_path(&self) -> Result<usize, CoreError> {
        // 補足情報: self.prev_timeline_element_idは、finish_current_active_train_pathが呼ばれたときにNoneにリセットされます。
        let current_path_id = self.active_train_status.require_after_depature()?;
        let train_path = self
            .schedule
            .find_train_path_from_id(current_path_id)
            .ok_or(ScheduleError::TrainPathNotFound {
                path_id: current_path_id,
            })?;
        let count = if let Some(perv_elem_id) = self.active_train_status.prev_timeline_element_id()
        {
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
    /// ## Errors
    /// - StoppingまたはRunning状態の際、運行中として保持しているpath_idやelement_idに対応するtrain_pathやtimeline_elementがscheduleに存在しない場合は、それぞれScheduleError::TrainPathNotFoundエラーやScheduleError::TimelineElementNotFoundエラーを返す。ほとんどこのエラーは発生しないが、発生したとしたら、異常な状態になっているので、アプリを再起動させたりしよう。
    pub fn dispatcher_core_info(&mut self) -> Result<CoreDispatcherInfo, CoreError> {
        let schedule = {
            let s = &self.schedule;
            CoreSchedueleInfo {
                id: *s.id(),
                name: s.name().into(),
            }
        };

        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature { prev_train_path_id } => {
                let next_train_path = if let Some(id) = prev_train_path_id {
                    self.schedule.find_nth_train_path_based_on_id(id, 0)?
                } else {
                    Some(self.schedule.find_first_train_path())
                }
                .map(|p| CoreTrainPathInfo {
                    id: *p.id(),
                    name: p.name().into(),
                    train_type: p.train_type().clone(),
                })
                .ok_or(DispatcherError::DirtyRead{details: "next_train_pathが無い状態にもかかわらず、適切にFinishに状態遷移できていません。".into()})?;

                Ok(CoreDispatcherInfo::BeforeDepature {
                    schedule,
                    next_train_path,
                })
            }

            ActiveTrainStatus::Stopping { .. } => Err(DispatcherError::DirtyRead {
                details: "Stopping状態が外部に露出しています。".into(),
            }
            .into()),

            ActiveTrainStatus::Running {
                current_train_path_id,
                current_timeline_element_id,
                current_element_start,
                ..
            } => {
                let validated_path = self
                    .schedule
                    .find_train_path_from_id(current_train_path_id)
                    .ok_or(ScheduleError::TrainPathNotFound {
                        path_id: current_train_path_id,
                    })?;
                let train_path = CoreTrainPathInfo {
                    id: *validated_path.id(),
                    name: validated_path.name().into(),
                    train_type: validated_path.train_type().clone(),
                };

                let validated_elem = validated_path
                    .find_timeline_element_from_id(current_timeline_element_id)
                    .ok_or(ScheduleError::TimelineElementNotFound {
                        element_id: current_timeline_element_id,
                    })?;

                let timeline_element = match validated_elem {
                    ValidatedTimelineElement::Segment(s) => CoreTimelineElementInfo::Segment {
                        id: *s.id(),
                        name: s.name().into(),
                        start: current_element_start,
                    },
                    ValidatedTimelineElement::Buffer(b) => CoreTimelineElementInfo::Buffer {
                        id: *b.id(),
                        name: b.name().map(Into::into),
                        start: current_element_start,
                    },
                };
                let next_timeline_element = validated_path
                    .find_nth_timeline_element_based_on_id(current_timeline_element_id, 0)?
                    .map(|elem| match elem {
                        ValidatedTimelineElement::Segment(s) => {
                            CoreNextTimelineElementInfo::Segment {
                                id: *s.id(),
                                name: s.name().into(),
                            }
                        }
                        ValidatedTimelineElement::Buffer(b) => {
                            CoreNextTimelineElementInfo::Buffer {
                                id: *b.id(),
                                name: b.name().map(Into::into),
                            }
                        }
                    });

                let mut tasks = Vec::<CoreTaskInfo>::new();
                self.schedule
                    .tasks()
                    .filter(|t| {
                        t.segment_id()
                            .map(|id| *id == current_timeline_element_id)
                            .unwrap_or(false)
                    })
                    .map(|t| CoreTaskInfo {
                        id: *t.id(),
                        title: t.title().into(),
                        note: t.note().map(Into::into),
                        segment_id: t.segment_id().copied(),
                        status: t.task_status().clone(),
                    })
                    .for_each(|t| tasks.push(t));
                Ok(CoreDispatcherInfo::Running {
                    schedule,
                    train_path,
                    timeline_element,
                    next_timeline_element,
                    tasks,
                })
            }
            ActiveTrainStatus::Finished => Ok(CoreDispatcherInfo::Finished { schedule }),
        }
    }

    pub fn pending_tasks<'a>(&'a self) -> impl Iterator<Item = CoreTaskInfo> + 'a {
        // 学習メモ：所有権ごと返しているのに、ライフタイムパラメーターが必要な理由。
        // self.schedule.pending_tasks()は、impl Iterator<Item = &ValidatedTask>を返す。これをmapでCoreTaskInfoに変換しているが、mapのクロージャーは、&ValidatedTaskを受け取ってCoreTaskInfoを返す形になっている。つまり、mapのクロージャーは、&ValidatedTaskのライフタイムに依存している。
        // このため、pending_tasks関数自体も、&selfのライフタイムに依存する形で、impl Iterator<Item = CoreTaskInfo> + 'aという返り値の型を指定する必要がある。
        // この関数(pending_tasks)呼び出しは、selfが生きている間でなければならないぞってことね。
        self.schedule.pending_tasks().map(|t| CoreTaskInfo {
            id: *t.id(),
            title: t.title().into(),
            note: t.note().map(Into::into),
            segment_id: t.segment_id().copied(),
            status: t.task_status().clone(),
        })
    }

    ///
    /// ## Errors
    /// - Stopping状態であれば、`DispatcherError::NoTrainPathSet`エラーを返す。
    /// - Running状態であれば、`DispatcherError::PreviosElementStillRunning`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone`エラーを返す。
    fn as_before(&mut self) -> Result<BeforeDepartureOps<'_>, CoreError> {
        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature { prev_train_path_id } => Ok(BeforeDepartureOps {
                d: self,
                prev_train_path_id,
            }),
            ActiveTrainStatus::Stopping {
                current_train_path_id,
                ..
            } => Err(DispatcherError::PreviosTrainPathStillSet {
                path_id: current_train_path_id,
            }
            .into()),
            ActiveTrainStatus::Running {
                current_timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: current_timeline_element_id,
            }
            .into()),
            ActiveTrainStatus::Finished => Err(DispatcherError::AllTheTrainPathIsGone.into()),
        }
    }

    /// ## Errors
    /// - BeforeDepature状態であれば、`DispatcherError::NoTrainPathSet
    /// `エラーを返す。
    /// - Running状態であれば、`DispatcherError::PreviosElementStillRunning`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone`エラーを返す。
    fn as_stopping(&mut self) -> Result<StoppingOps<'_>, CoreError> {
        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature { .. } => Err(DispatcherError::NoTrainPathSet.into()),
            ActiveTrainStatus::Stopping {
                current_train_path_id,
                prev_train_path_id,
                prev_timeline_element_id,
            } => Ok(StoppingOps {
                d: self,
                current_train_path_id,
                prev_train_path_id,
                prev_timeline_element_id,
            }),
            ActiveTrainStatus::Running {
                current_timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: current_timeline_element_id,
            }
            .into()),
            ActiveTrainStatus::Finished => Err(DispatcherError::AllTheTrainPathIsGone.into()),
        }
    }
    /// ## Errors
    /// - BeforeDepature状態であれば、`DispatcherError::NoTrainPathSet`エラーを返す。
    /// - Stopping状態であれば、`DispatcherError::NoElementsRunning`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone `エラーを返す。
    fn as_running(&mut self) -> Result<RunningOps<'_>, CoreError> {
        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature { .. } => Err(DispatcherError::NoTrainPathSet.into()),
            ActiveTrainStatus::Stopping { .. } => Err(DispatcherError::NoElementsRunning.into()),
            ActiveTrainStatus::Running {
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
            ActiveTrainStatus::Finished => Err(DispatcherError::AllTheTrainPathIsGone.into()),
        }
    }
    fn transition_to_before(&mut self, prev_train_path_id: Option<Uuid>) {
        self.active_train_status = ActiveTrainStatus::BeforeDepature { prev_train_path_id };
    }
    fn transition_to_stopping(
        &mut self,
        current_train_path_id: Uuid,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    ) {
        self.active_train_status = ActiveTrainStatus::Stopping {
            current_train_path_id,
            prev_train_path_id,
            prev_timeline_element_id,
        };
    }
    fn transition_to_running(
        &mut self,
        current_train_path_id: Uuid,
        current_timeline_element_id: Uuid,
        current_element_start: DateTime<Utc>,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    ) {
        self.active_train_status = ActiveTrainStatus::Running {
            current_train_path_id,
            current_timeline_element_id,
            current_element_start,
            prev_train_path_id,
            prev_timeline_element_id,
        };
    }
    fn transition_to_finished(&mut self) {
        self.active_train_status = ActiveTrainStatus::Finished;
    }
}
// ----------------------
// その他ヘルパー関数
// ----------------------

#[derive(Debug, Clone)]
enum ActiveTrainStatus {
    BeforeDepature {
        prev_train_path_id: Option<Uuid>,
    },
    Stopping {
        current_train_path_id: Uuid,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    },
    Running {
        current_train_path_id: Uuid,
        current_timeline_element_id: Uuid,
        current_element_start: DateTime<Utc>,
        prev_train_path_id: Option<Uuid>,
        prev_timeline_element_id: Option<Uuid>,
    },
    Finished,
}

impl ActiveTrainStatus {
    // ----------------------
    // matchヘルパー
    // ----------------------

    /// StoppingまたはRunning状態であることを確認した後、train_path_idのコピーを返す。
    /// &self -> Result<(train_path_id, timeline_element_id, element_start), DispatcherError>
    /// ## Errors
    /// - BeforeDepature状態であれば、`DispatcherError::NoTrainPathSet`エラーを返す。
    /// - Finished状態であれば、`DispatcherError::AllTheTrainPathIsGone`エラーを返す。
    fn require_after_depature(&self) -> Result<Uuid, DispatcherError> {
        match self {
            Self::BeforeDepature { .. } => Err(DispatcherError::NoTrainPathSet),
            Self::Stopping {
                current_train_path_id,
                ..
            } => Ok(*current_train_path_id),
            Self::Running {
                current_train_path_id,
                ..
            } => Ok(*current_train_path_id),
            Self::Finished { .. } => Err(DispatcherError::AllTheTrainPathIsGone),
        }
    }
    fn current_timeline_element_id(&self) -> Option<Uuid> {
        if let Self::Running {
            current_timeline_element_id,
            ..
        } = self
        {
            Some(*current_timeline_element_id)
        } else {
            None
        }
    }
    fn prev_train_path_id(&self) -> Option<Uuid> {
        match self {
            Self::BeforeDepature { prev_train_path_id } => *prev_train_path_id,
            Self::Stopping {
                prev_train_path_id, ..
            } => *prev_train_path_id,
            Self::Running {
                prev_train_path_id, ..
            } => *prev_train_path_id,
            Self::Finished { .. } => None,
        }
    }
    fn prev_timeline_element_id(&self) -> Option<Uuid> {
        match self {
            Self::BeforeDepature { .. } => None,
            Self::Stopping {
                prev_timeline_element_id,
                ..
            } => *prev_timeline_element_id,
            Self::Running {
                prev_timeline_element_id,
                ..
            } => *prev_timeline_element_id,
            Self::Finished { .. } => None,
        }
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_1() {}
}
