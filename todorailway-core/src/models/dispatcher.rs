use chrono::{DateTime, Utc};

use crate::models::validated::{ValidatedSchedule, ValidatedTimelineElement, ValidatedTrainPath};

// ❌ アンチパターン： Dispatcher が個別の要素（Segment）の内部をいじりすぎる TrainDispatcher はあくまで「全体を俯瞰して、今どこにいるかを見つける」のが仕事。 もし「セグメントの開始時間を記録する」ロジックを Dispatcher の中に長々と書いてしまうと、Dispatcher が巨大になりすぎてしまう。 「Dispatcher は見つけ出し、更新はその対象（Segment/TrainPath）自身にやらせる」 という、責任の委譲を意識しよう。 指令員はマイクで指示を出すのが仕事であって、運転席に座って直接ブレーキを引くわけじゃないからね。
#[derive(Debug, Clone)]
pub struct TrainDispatcher {
    pub schedule: ValidatedSchedule,
}

impl TrainDispatcher {
    pub fn from(schedule: &ValidatedSchedule) -> Self {
        Self {
            schedule: schedule.clone(),
        }
    }

    pub fn find_active_train_path(&self, now: DateTime<Utc>) -> Option<&ValidatedTrainPath> {
        let mut paths = self.schedule.train_paths();

        let active_path = paths.find(|path| {
            let (start, end) = path.planned_time_range().start_and_end();
            start <= now && now < end
        });

        active_path
    }

    pub fn find_active_timeline_element(
        &self,
        now: DateTime<Utc>,
    ) -> Option<&ValidatedTimelineElement> {
        self.find_active_train_path_and_timeline_element(now)
            .map(|path_elem| path_elem.1)
    }

    pub fn find_active_train_path_and_timeline_element(
        &self,
        now: DateTime<Utc>,
    ) -> Option<(&ValidatedTrainPath, &ValidatedTimelineElement)> {
        let active_path = self.find_active_train_path(now);

        let active_element = active_path.and_then(|path| {
            path.timeline_elements().find(|element| {
                let (start, end) = element.planned_time_range().start_and_end();
                start <= now && now < end
            })
        });

        // 学習メモ：zipは2つのOptionを1つのOption<(T,U)>に変換するメソッド！！便利だぜ
        active_path.zip(active_element)
    }
}
