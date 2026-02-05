use chrono::{DateTime, Utc};

use crate::models::validated::{ValidatedSchedule, ValidatedTimelineElement, ValidatedTrainPath};

// ❌ アンチパターン： Dispatcher が個別の要素（Segment）の内部をいじりすぎる TrainDispatcher はあくまで「全体を俯瞰して、今どこにいるかを見つける」のが仕事。 もし「セグメントの開始時間を記録する」ロジックを Dispatcher の中に長々と書いてしまうと、Dispatcher が巨大になりすぎてしまう。 「Dispatcher は見つけ出し、更新はその対象（Segment/TrainPath）自身にやらせる」 という、責任の委譲を意識しよう。 指令員はマイクで指示を出すのが仕事であって、運転席に座って直接ブレーキを引くわけじゃないからね。

// TrainDispatcher は今、「今この瞬間の点」を完璧に捉えられるようになった。 次は、「点と点をつないで、線にする」 ロジック、つまり 「前後の要素との関係性」 を見る機能を追加してみない？
// 例えば、実績を入力する時に：
// 「前の要素が終わっていないのに、次の要素を始めていいのか？」
// 「予定より遅れているが、次の駅の到着予定はどう修正すべきか？」
// これらは TrainDispatcher が ValidatedSchedule を知っているからこそ計算できる、非常に付加価値の高いロジックだよ。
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
        // このmutはIteratorのカーソルを可変にするイメージ。もとのNonEmpty<ValidatedTrainPath>は何ら変更されないよ。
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
            // このpathは暗黙的にmutableになる。コンパイラがクロージャのロジックを見て、ああ可変にしとくか、ってしてくれる。
            path.timeline_elements().find(|element| {
                let (start, end) = element.planned_time_range().start_and_end();
                start <= now && now < end
            })
        });

        // 学習メモ：zipは2つのOptionを1つのOption<(T,U)>に変換するメソッド！！便利だぜ
        active_path.zip(active_element)
    }
}
