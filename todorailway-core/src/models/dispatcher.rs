use chrono::{DateTime, Utc};

use uuid::Uuid;

use crate::{
    error::{CoreError, DispatcherError, ScheduleError},
    models::{
        dispatcher_info::{
            CoreDispatcherInfo, CoreSchedueleInfo, CoreTaskInfo, CoreTimelineElementInfo,
            CoreTrainPathInfo,
        },
        validated::{ValidatedSchedule, ValidatedTimeRange, ValidatedTimelineElement},
    },
};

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
            active_train_status: ActiveTrainStatus::Idle,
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

    // === Path系 ===

    pub fn activate_train_path_from_id(&mut self, id: Uuid) -> Result<(), CoreError> {
        self.active_train_status.require_idle()?;
        self.active_train_status = ActiveTrainStatus::Pending { train_path_id: id };
        Ok(())
    }
    pub fn activate_first_train_path(&mut self) -> Result<(), CoreError> {
        self.active_train_status.require_idle()?;

        let first_path_id = *self.schedule.find_first_train_path().id();

        self.active_train_status = ActiveTrainStatus::Pending {
            train_path_id: first_path_id,
        };

        Ok(())
    }

    pub fn activate_train_path_from_now(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        self.active_train_status.require_idle()?;

        let path_id = *self
            .schedule
            .find_train_path_from_now(now)
            .ok_or(ScheduleError::NoTrainPathPlannedForNow)?
            .id();

        self.active_train_status = ActiveTrainStatus::Pending {
            train_path_id: path_id,
        };

        Ok(())
    }

    /// pendingであればいつでも成功する
    /// 終了させたtrain_pathのIdを返す
    pub fn finish_current_active_train_path(&mut self) -> Result<Uuid, CoreError> {
        let path_id_to_finish = self.active_train_status.require_pending()?;

        self.previous_train_path_id = Some(path_id_to_finish);
        self.previous_timeline_element_id = None; // pathが変わるタイミングでtimeline_elementのpreviousはリセットすることにしよう
        self.active_train_status = ActiveTrainStatus::Idle;
        Ok(path_id_to_finish)
    }

    /// pendingでなければならない
    pub fn proceed_next_train_path(&mut self) -> Result<(), CoreError> {
        let previous_path_id = self
            .previous_train_path_id
            .ok_or(DispatcherError::PreviousTrainPathNotFound)?;

        let next_path_id = self
            .schedule
            .find_nth_train_path_based_on_id(previous_path_id, 0)?
            .ok_or(DispatcherError::AllTheTrainPathIsGone)?
            .id();

        self.activate_train_path_from_id(*next_path_id)?;
        Ok(())
    }

    /// 現在運行中のPathも含める
    pub fn count_unfinished_path(&self) -> Result<usize, CoreError> {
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

    pub fn has_previous_train_path(&self) -> Result<bool, CoreError> {
        Ok(self.previous_train_path_id.is_some())
    }

    // === Element系 ===

    pub fn activate_first_timeline_element(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        let path_id = self.active_train_status.require_pending()?;
        let train_path = self.schedule.find_train_path_from_id(path_id)?;

        // TODO: self.active_train_statusとscheduleのtrain_pathの状態を別々で遷移させているから同時に遷移させるヘルパー関数の導入をしよう。
        let first_elem_id = *train_path.find_first_timeline_element().id();

        self.active_train_status = ActiveTrainStatus::Running {
            train_path_id: path_id,
            timeline_element_id: first_elem_id,
            element_start: now,
        };

        Ok(())
    }

    pub fn activate_timeline_element_from_id(
        &mut self,
        id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<(), CoreError> {
        let path_id = self.active_train_status.require_pending()?;
        let train_path = self.schedule.find_train_path_from_id(path_id)?;

        let elem_id = *train_path
            .find_timeline_element_from_id(id)
            .ok_or(ScheduleError::TimelineElementNotFound { element_id: id })?
            .id();

        self.active_train_status = ActiveTrainStatus::Running {
            train_path_id: path_id,
            timeline_element_id: elem_id,
            element_start: now,
        };

        Ok(())
    }

    /// 現在のpath_id及び、終了させたtimeline_elementのUuidを返す
    /// DateTime<Utc> -> Result<(path_id, elem_id), CoreError>
    pub fn finish_current_active_timeline_element(
        &mut self,
        now: DateTime<Utc>,
    ) -> Result<(Uuid, Uuid), CoreError> {
        // 1. elementがそもそも運行中かどうか確認
        // 学習メモ：借用はなるべく手短に。
        // 「match は『状態の判定とデータの取り出し』だけに使い、重い処理や self の変更はその外側で行う」。 この「判定」と「実行」の分離を意識するだけで、ライフタイムの悩みは 8 割解決する
        let (path_id, elem_id, elem_start) = self.active_train_status.require_running()?;

        // 2. 実績の整合性をTimeRange型のコンストラクタ経由で確認

        let actual_time_range = ValidatedTimeRange::new(elem_start, now)?;

        // 3. 運行中のelementやそれを内包するpathがscheduleに存在するか確認
        let train_path = self.schedule.find_train_path_mut_from_id(path_id)?;

        let timeline_element = train_path
            .timeline_elements_mut()
            .find(|elem| *elem.id() == elem_id)
            .ok_or(ScheduleError::TimelineElementNotFound {
                element_id: elem_id,
            })?;

        // 4. timeline_elementがsegmentならば実績を保存
        if let ValidatedTimelineElement::Segment(s) = timeline_element {
            s.time_manager_mut().set_actual(actual_time_range);
        };

        // 5. リセット
        self.previous_timeline_element_id = Some(elem_id);
        self.active_train_status = ActiveTrainStatus::Pending {
            train_path_id: path_id,
        };

        Ok((path_id, elem_id))
    }

    pub fn proceed_next_timeline_element(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        let path_id = self.active_train_status.require_pending()?;
        let prev_elem_id = self
            .previous_timeline_element_id
            .ok_or(DispatcherError::PreviousElementNotFound)?;

        let next_elem_id = *self
            .schedule
            .find_train_path_from_id(path_id)?
            .find_nth_timeline_element_based_on_id(prev_elem_id, 0)?
            .ok_or(DispatcherError::AllTheTimelineElementIsGone)?
            .id();

        self.activate_timeline_element_from_id(next_elem_id, now)?;

        Ok(())
    }

    /// 現在のtrain_pathの中で、未完了のelementがいくつあるか数える関数
    /// 現在運行中のElementも含める
    pub fn count_unfinished_timeline_element(&self) -> Result<usize, CoreError> {
        // 補足情報: self.previous_timeline_element_idは、finish_current_active_train_pathが呼ばれたときにNoneにリセットされます。
        let current_path_id = self.active_train_status.require_not_idle()?;
        let count = if let Some(perv_elem_id) = self.previous_timeline_element_id {
            self.schedule
                .find_train_path_from_id(current_path_id)?
                .timeline_elements()
                .skip_while(|elem| *elem.id() == perv_elem_id)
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

    pub fn has_previous_timeline_element(&self) -> Result<bool, CoreError> {
        Ok(self.previous_timeline_element_id.is_some())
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
            ActiveTrainStatus::Idle => {
                let unfinished_path_count = self.count_unfinished_path()?;
                if unfinished_path_count == 0 {
                    Ok(CoreDispatcherInfo::Finished { schedule })
                } else {
                    Ok(CoreDispatcherInfo::BeforeDepature { schedule })
                }
            }

            ActiveTrainStatus::Pending { train_path_id } => {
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
        }
    }
}
// ----------------------
// その他ヘルパー関数
// ----------------------
// fn activate_timeline_element(
//     &mut self,
//     path_id: Uuid,
//     timeline_element: &mut ValidatedTimelineElement,
//     now: DateTime<Utc>,
// ) -> Result<(), CoreError> {
//     timeline_element
//         .timeline_element_status_mut()
//         .transition_to_running()?;

//     self.active_train_status
//         .transition_to_running(path_id, *timeline_element.id(), now)?;

//     Ok(())
// }

#[derive(Debug, Clone)]
pub enum ActiveTrainStatus {
    Idle,
    Pending {
        train_path_id: Uuid,
    },
    Running {
        train_path_id: Uuid,
        timeline_element_id: Uuid,
        element_start: DateTime<Utc>,
    },
}

impl ActiveTrainStatus {
    // ----------------------
    // ゲッター
    // ----------------------
    pub fn active_train_path_id(&self) -> Option<Uuid> {
        match self {
            Self::Pending { train_path_id } => Some(*train_path_id),
            Self::Running { train_path_id, .. } => Some(*train_path_id),

            Self::Idle => None,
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
    // 状態遷移ヘルパー
    // ----------------------

    // ----------------------
    // matchヘルパー
    // ----------------------
    pub fn require_idle(&self) -> Result<(), DispatcherError> {
        match self {
            Self::Idle => Ok(()),
            Self::Pending { train_path_id } => Err(DispatcherError::PreviosTrainPathStillSet {
                path_id: *train_path_id,
            }),
            Self::Running {
                timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: *timeline_element_id,
            }),
        }
    }
    /// Pending状態であることを確認した後、Pendingのフィールドの値のコピーを返す。
    /// &self -> Result<train_path_id, DispatcherError>
    pub fn require_pending(&self) -> Result<Uuid, DispatcherError> {
        match self {
            Self::Idle => Err(DispatcherError::NoTrainPathSet),
            Self::Pending { train_path_id } => Ok(*train_path_id),
            Self::Running {
                timeline_element_id,
                ..
            } => Err(DispatcherError::PreviosElementStillRunning {
                element_id: *timeline_element_id,
            }),
        }
    }

    /// Running状態であることを確認した後、Runningのフィールドの値のコピーを返す。
    /// &self -> Result<(train_path_id, timeline_element_id, element_start), DispatcherError>
    pub fn require_running(&self) -> Result<(Uuid, Uuid, DateTime<Utc>), DispatcherError> {
        match self {
            Self::Idle => Err(DispatcherError::NoTrainPathSet),
            Self::Pending { .. } => Err(DispatcherError::NoElementsRunning),
            Self::Running {
                train_path_id,
                timeline_element_id,
                element_start,
            } => Ok((*train_path_id, *timeline_element_id, *element_start)),
        }
    }

    /// Idle状態で「ない」ことを確認した後、train_path_idのコピーを返す。
    /// &self -> Result<(train_path_id, timeline_element_id, element_start), DispatcherError>
    pub fn require_not_idle(&self) -> Result<Uuid, DispatcherError> {
        match self {
            Self::Idle => Err(DispatcherError::NoTrainPathSet),
            Self::Pending { train_path_id } => Ok(*train_path_id),
            Self::Running { train_path_id, .. } => Ok(*train_path_id),
        }
    }
}

#[cfg(test)]
mod test {
    #[test]
    fn test_1() {}
}
