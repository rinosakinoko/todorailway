use chrono::{DateTime, Utc};

use uuid::Uuid;

use crate::{
    error::{CoreError, DispatcherError, ScheduleError},
    models::{
        dispatcher_info::{
            CoreDispatcherInfo, CoreSchedueleInfo, CoreTaskInfo, CoreTimelineElementInfo,
            CoreTrainPathInfo,
        },
        validated::{ValidatedSchedule, ValidatedTimelineElement},
    },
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
    previous_train_path_id: Option<Uuid>,
    previous_timeline_element_id: Option<Uuid>,
}

impl TrainDispatcher {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn from(schedule: &ValidatedSchedule) -> Self {
        Self {
            schedule: schedule.clone(),
            active_train_status: ActiveTrainStatus::BeforeDepature,
            previous_train_path_id: None,
            previous_timeline_element_id: None,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn schedule(&self) -> &ValidatedSchedule {
        &self.schedule
    }
    // ----------------------
    // 運行管理系関数
    // ----------------------
    pub fn start(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        if let Ok(mut before_ops) = self.as_before() {
            before_ops.activate_first_train_path()?;
        };
        self.as_stopping()?.activate_first_timeline_element(now)
    }
    pub fn end(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        self.as_running()?
            .finish_current_active_timeline_element(now)?;
        if self.count_unfinished_timeline_element_in_current_path()? == 0 {
            self.as_stopping()?.finish_current_active_train_path()?;
            self.as_stopping()?.proceed_next_train_path()?;
        };
        Ok(())
    }
    pub fn next(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        match self.as_stopping()?.proceed_next_timeline_element(now) {
            Err(CoreError::DispatcherError(DispatcherError::PreviousElementNotFound)) => {
                self.as_stopping()?.activate_first_timeline_element(now)
            }
            Err(e) => Err(e),
            Ok(()) => Ok(()),
        }
    }
    /// 現在運行中のPathも含める
    fn count_unfinished_path(&self) -> Result<usize, CoreError> {
        let count = if let Some(prev_path_id) = self.previous_train_path_id {
            self.schedule
                .train_paths()
                .skip_while(|path| *path.id() == prev_path_id)
                .skip(1) // previousの次のpathからカウントするためにskip(1)する
                .count()
        } else {
            self.schedule.train_paths().count()
        };

        Ok(count)
    }

    /// 現在のtrain_pathの中で、未完了のelementがいくつあるか数える関数
    /// 現在運行中のElementも含める
    fn count_unfinished_timeline_element_in_current_path(&self) -> Result<usize, CoreError> {
        // 補足情報: self.previous_timeline_element_idは、finish_current_active_train_pathが呼ばれたときにNoneにリセットされます。
        let current_path_id = self.active_train_status.require_not_before_depature()?;
        let count = if let Some(perv_elem_id) = self.previous_timeline_element_id {
            self.schedule
                .find_train_path_from_id(current_path_id)?
                .timeline_elements()
                .skip_while(|elem| *elem.id() != perv_elem_id)
                .skip(1) // previousの次のelementからカウントするためにskip(1)する
                .count()
        } else {
            self.schedule
                .find_train_path_from_id(current_path_id)?
                .timeline_elements()
                .count()
        };

        Ok(count)
    }

    // -----------------------
    // データ取得
    // -----------------------
    pub fn dispatcher_core_info(&mut self) -> Result<CoreDispatcherInfo, CoreError> {
        let schedule = {
            let s = self.schedule();
            CoreSchedueleInfo {
                id: *s.id(),
                name: s.name().into(),
            }
        };

        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature => {
                Ok(CoreDispatcherInfo::BeforeDepature { schedule })
            }

            ActiveTrainStatus::Stopping { train_path_id } => {
                let validated_path = self.schedule().find_train_path_from_id(train_path_id)?;
                let train_path = CoreTrainPathInfo {
                    id: *validated_path.id(),
                    name: validated_path.name().into(),
                    train_type: validated_path.train_type().clone(),
                };
                Ok(CoreDispatcherInfo::Stopping {
                    schedule,
                    train_path,
                })
            }
            ActiveTrainStatus::Running {
                train_path_id,
                timeline_element_id,
                element_start,
            } => {
                let validated_path = self.schedule().find_train_path_from_id(train_path_id)?;
                let train_path = CoreTrainPathInfo {
                    id: *validated_path.id(),
                    name: validated_path.name().into(),
                    train_type: validated_path.train_type().clone(),
                };

                let validated_elem = validated_path
                    .find_timeline_element_from_id(timeline_element_id)
                    .ok_or(ScheduleError::TimelineElementNotFound {
                        element_id: timeline_element_id,
                    })?;

                let timeline_element = match validated_elem {
                    ValidatedTimelineElement::Segment(s) => CoreTimelineElementInfo::Segment {
                        id: *s.id(),
                        name: s.name().into(),
                        start: element_start,
                    },
                    ValidatedTimelineElement::Buffer(b) => CoreTimelineElementInfo::Buffer {
                        id: *b.id(),
                        name: b.name().map(Into::into),
                        start: element_start,
                    },
                };

                let mut tasks = Vec::<CoreTaskInfo>::new();
                self.schedule()
                    .tasks()
                    .filter(|t| {
                        t.segment_id()
                            .map(|id| *id == timeline_element_id)
                            .unwrap_or(false)
                    })
                    .map(|t| CoreTaskInfo {
                        id: *t.id(),
                        title: t.title().into(),
                        note: t.note().map(Into::into),
                        segment_id: t.segment_id().copied(),
                    })
                    .for_each(|t| tasks.push(t));
                Ok(CoreDispatcherInfo::Running {
                    schedule,
                    train_path,
                    timeline_element,
                    tasks,
                })
            }
            ActiveTrainStatus::Finished => Ok(CoreDispatcherInfo::Finished { schedule }),
        }
    }
    fn as_before(&mut self) -> Result<BeforeDepartureOps<'_>, CoreError> {
        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature => Ok(BeforeDepartureOps { d: self }),
            ActiveTrainStatus::Stopping { train_path_id } => {
                Err(DispatcherError::PreviosTrainPathStillSet {
                    path_id: train_path_id,
                }
                .into())
            }
            ActiveTrainStatus::Running {
                timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: timeline_element_id,
            }
            .into()),
            ActiveTrainStatus::Finished => Err(DispatcherError::AllTheTrainPathIsGone.into()),
        }
    }
    fn as_stopping(&mut self) -> Result<StoppingOps<'_>, CoreError> {
        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature => Err(DispatcherError::NoTrainPathSet.into()),
            ActiveTrainStatus::Stopping { train_path_id } => Ok(StoppingOps {
                d: self,
                train_path_id,
            }),
            ActiveTrainStatus::Running {
                timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: timeline_element_id,
            }
            .into()),
            ActiveTrainStatus::Finished => Err(DispatcherError::AllTheTrainPathIsGone.into()),
        }
    }
    fn as_running(&mut self) -> Result<RunningOps<'_>, CoreError> {
        match self.active_train_status {
            ActiveTrainStatus::BeforeDepature => Err(DispatcherError::NoTrainPathSet.into()),
            ActiveTrainStatus::Stopping { .. } => Err(DispatcherError::NoElementsRunning.into()),
            ActiveTrainStatus::Running {
                train_path_id,
                timeline_element_id,
                element_start,
            } => Ok(RunningOps {
                d: self,
                train_path_id,
                timeline_element_id,
                element_start,
            }),
            ActiveTrainStatus::Finished => Err(DispatcherError::AllTheTrainPathIsGone.into()),
        }
    }
    fn transition_to_before(&mut self) {
        self.active_train_status = ActiveTrainStatus::BeforeDepature;
    }
    fn transition_to_stopping(&mut self, train_path_id: Uuid) {
        self.active_train_status = ActiveTrainStatus::Stopping { train_path_id };
    }
    fn transition_to_running(
        &mut self,
        train_path_id: Uuid,
        timeline_element_id: Uuid,
        element_start: DateTime<Utc>,
    ) {
        self.active_train_status = ActiveTrainStatus::Running {
            train_path_id,
            timeline_element_id,
            element_start,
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
pub enum ActiveTrainStatus {
    BeforeDepature,
    Stopping {
        train_path_id: Uuid,
    },
    Running {
        train_path_id: Uuid,
        timeline_element_id: Uuid,
        element_start: DateTime<Utc>,
    },
    Finished,
}

impl ActiveTrainStatus {
    // ----------------------
    // ゲッター
    // ----------------------
    pub fn active_train_path_id(&self) -> Option<Uuid> {
        match self {
            Self::BeforeDepature => None,
            Self::Stopping { train_path_id } => Some(*train_path_id),
            Self::Running { train_path_id, .. } => Some(*train_path_id),
            Self::Finished => None,
        }
    }
    pub fn active_timeline_element_id(&self) -> Option<Uuid> {
        match self {
            Self::Running {
                timeline_element_id,
                ..
            } => Some(*timeline_element_id),
            _ => None,
        }
    }

    // ----------------------
    // matchヘルパー
    // ----------------------

    /// Idle状態で「ない」ことを確認した後、train_path_idのコピーを返す。
    /// &self -> Result<(train_path_id, timeline_element_id, element_start), DispatcherError>
    pub fn require_not_before_depature(&self) -> Result<Uuid, DispatcherError> {
        match self {
            Self::BeforeDepature => Err(DispatcherError::NoTrainPathSet),
            Self::Stopping { train_path_id } => Ok(*train_path_id),
            Self::Running { train_path_id, .. } => Ok(*train_path_id),
            Self::Finished => Err(DispatcherError::AllTheTrainPathIsGone),
        }
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_1() {}
}
