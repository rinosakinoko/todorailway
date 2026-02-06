use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{
    error::ProcessError,
    models::validated::{ValidatedSchedule, ValidatedTimelineElement, ValidatedTrainPath},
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
    active_train: ActiveTrain,
}

impl TrainDispatcher {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn from(schedule: &ValidatedSchedule) -> Self {
        Self {
            schedule: schedule.clone(),
            active_train: ActiveTrain::new(),
        }
    }
    // ----------------------
    // ゲッター
    // ----------------------
    pub fn active_train(&self) -> &ActiveTrain {
        &self.active_train
    }

    // ----------------------
    // セッター
    // ----------------------

    // ----------------------
    // その他公開関数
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

    // ----------------------
    // プライベートメソッド
    // ----------------------
}

#[derive(Debug, Clone)]
pub struct ActiveTrain {
    train_path_id: Option<Uuid>,
    timeline_element_id: Option<Uuid>,
    element_start: Option<DateTime<Utc>>,
    element_end: Option<DateTime<Utc>>,
}

impl ActiveTrain {
    // ----------------------
    // コンストラクター
    // ----------------------
    fn new() -> Self {
        Self {
            train_path_id: None,
            timeline_element_id: None,
            element_start: None,
            element_end: None,
        }
    }
    // ----------------------
    // ゲッター
    // ----------------------
    pub fn train_path_id(&self) -> Option<&Uuid> {
        self.train_path_id.as_ref()
    }
    pub fn timeline_element_id(&self) -> Option<&Uuid> {
        self.timeline_element_id.as_ref()
    }
    // ----------------------
    // セッター
    // ----------------------
    pub fn set_train_path_id(&mut self, id: Uuid) -> Result<(), ProcessError> {}
    pub fn set_timeline_element_id(&mut self, id: Uuid) -> Result<(), ProcessError> {}
    pub fn set_element_start(&mut self, start: DateTime<Utc>) -> Result<(), ProcessError> {}
    pub fn set_element_end(&mut self, end: DateTime<Utc>) -> Result<(), ProcessError> {}
}
