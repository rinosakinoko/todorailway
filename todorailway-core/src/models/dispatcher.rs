use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    error::{CoreError, RunningError},
    models::{
        common::TimeRange,
        validated::{ValidatedSchedule, ValidatedTimelineElement, ValidatedTrainPath},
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
}

impl TrainDispatcher {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn from(schedule: &ValidatedSchedule) -> Self {
        Self {
            schedule: schedule.clone(),
            active_train_status: ActiveTrainStatus::Idle,
        }
    }
    // ----------------------
    // ゲッター
    // ----------------------
    pub fn active_train_path_id(&self) -> Option<Uuid> {
        match self.active_train_status {
            ActiveTrainStatus::Pending { train_path_id } => Some(train_path_id),
            ActiveTrainStatus::Running { train_path_id, .. } => Some(train_path_id),
            ActiveTrainStatus::Finished { train_path_id, .. } => Some(train_path_id),
            ActiveTrainStatus::Idle => None,
        }
    }
    pub fn active_timeline_element_id(&self) -> Option<Uuid> {
        match self.active_train_status {
            ActiveTrainStatus::Running {
                timeline_element_id,
                ..
            } => Some(timeline_element_id),
            _ => None,
        }
    }

    // ----------------------
    // セッター
    // ----------------------

    // ----------------------
    // 検索系関数
    // ----------------------
    pub fn find_planned_train_path(&self, now: DateTime<Utc>) -> Option<&ValidatedTrainPath> {
        // このmutはIteratorのカーソルを可変にするイメージ。もとのNonEmpty<ValidatedTrainPath>は何ら変更されないよ。
        let mut paths = self.schedule.train_paths();

        let active_path = paths.find(|path| path.planned_time_range().is_active(now));

        active_path
    }

    pub fn find_planned_timeline_element(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTimelineElement> {
        self.find_planned_train_path_and_timeline_element(now)
            .map(|path_elem| path_elem.1)
    }

    pub fn find_planned_train_path_and_timeline_element(
        &self,
        now: DateTime<Utc>,
    ) -> Option<(&ValidatedTrainPath, &ValidatedTimelineElement)> {
        let active_path = self.find_planned_train_path(now);

        let active_element = active_path.and_then(|path| {
            // このpathは暗黙的にmutableになる。コンパイラがクロージャのロジックを見て、ああ可変にしとくか、ってしてくれる。
            path.timeline_elements()
                .find(|element| element.planned_time_range().is_active(now))
        });

        // 学習メモ：zipは2つのOptionを1つのOption<(T,U)>に変換するメソッド！！便利だぜ
        active_path.zip(active_element)
    }

    pub fn find_train_path_from_id(&self, id: Uuid) -> Option<&ValidatedTrainPath> {
        self.schedule.train_paths().find(|&path| *path.id() == id)
    }
    pub fn find_train_path_mut_from_id(&mut self, id: Uuid) -> Option<&mut ValidatedTrainPath> {
        self.schedule
            .train_paths_mut()
            .find(|path| *path.id() == id)
    }

    // ----------------------
    // 運行管理系関数
    // ----------------------
    pub fn set_train_path_id(&mut self, id: Uuid) -> Result<(), RunningError> {
        match self.active_train_status {
            ActiveTrainStatus::Idle => {
                self.active_train_status = ActiveTrainStatus::Pending { train_path_id: id };
                Ok(())
            }
            ActiveTrainStatus::Running { train_path_id, .. }
            | ActiveTrainStatus::Finished { train_path_id }
            | ActiveTrainStatus::Pending { train_path_id } => {
                Err(RunningError::PreviosTrainPathStillSet {
                    path_id: train_path_id,
                })
            }
        }
    }

    pub fn proceed_next_element(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        self.finish_current_active_element(now)?;
        unimplemented!()
    }

    // pub fn activate_element(&mut self, id: Uuid, now: DateTime<Utc>) -> Result<(), RunningError> {
    //     match self.active_train_status {
    //         Ac
    //     }
    //     let active_train = &mut self.active_train;
    //     if let Some(element_id) = active_train.timeline_element_id {
    //         return Err(RunningError::PreviosElementStillRunning { element_id });
    //     };
    //     active_train.timeline_element_id = Some(id);
    //     active_train.element_start = Some(now);
    //     Ok(())
    // }

    pub fn finish_current_active_element(&mut self, now: DateTime<Utc>) -> Result<(), CoreError> {
        // 1. elementがそもそも運行中かどうか確認
        // 学習メモ：借用はなるべく手短に。
        // 「match は『状態の判定とデータの取り出し』だけに使い、重い処理や self の変更はその外側で行う」。 この「判定」と「実行」の分離を意識するだけで、ライフタイムの悩みは 8 割解決する
        let (path_id, elem_id, elem_start) = match self.active_train_status {
            ActiveTrainStatus::Running {
                train_path_id,
                timeline_element_id,
                element_start,
            } => (train_path_id, timeline_element_id, element_start),
            _ => return Err(RunningError::NoElementsRunning)?,
        };

        // 2. 実績の整合性をTimeRange型のコンストラクタ経由で確認

        let actual_time_range = TimeRange::new(elem_start, now)?;

        // 3. 運行中のelementやそれを内包するpathがscheduleに存在するか確認
        let train_path = self
            .find_train_path_mut_from_id(path_id)
            .ok_or(RunningError::TrainPathNotFound { path_id })?;

        let timeline_element = train_path
            .timeline_elements_mut()
            .find(|elem| *elem.id() == elem_id)
            .ok_or(RunningError::TimelineElementNotFound {
                element_id: elem_id,
            })?;

        // 4. timeline_elementがsegmentならば実績を保存
        if let ValidatedTimelineElement::Segment(s) = timeline_element {
            s.time_manager_mut().set_actual(actual_time_range);
        };

        // 5. リセット
        self.active_train_status = ActiveTrainStatus::Pending {
            train_path_id: path_id,
        };

        Ok(())
    }
}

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
    Finished {
        train_path_id: Uuid,
    },
}

#[cfg(test)]
mod test {
    #[test]
    fn test_1() {}
}
