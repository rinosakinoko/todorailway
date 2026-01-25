use crate::error::CoreError;
use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActiveScheduleManager {
    pub(crate) id: Uuid,
    pub(crate) schedule_name: String,
    pub(crate) note: Option<String>,
    pub(crate) active_date: NaiveDate,
    pub(crate) is_archived: bool,
    pub(crate) updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    pub(crate) staffs: Vec<ActiveStaff>,
}

impl ActiveScheduleManager {
    pub fn try_from(json: &str) -> Result<Self, CoreError> {
        let mut manager: Self = serde_json::from_str(json)?;
        manager.ensure_not_empty()?; // コレクションがemptyである場合、論外としてエラー
        manager.sort_staffs_and_segments();
        manager.validate()?; // 論理的整合性を確認
        manager.refresh_cache();
        Ok(manager)
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        for staff in &self.staffs {
            staff.validate()?;
        }
        Ok(())
    }

    pub fn refresh_cache(&mut self) {
        for staff in &mut self.staffs {
            staff.refresh_cache();
        }
    }
    fn ensure_not_empty(&self) -> Result<(), CoreError> {
        if self.staffs.is_empty() {
            return Err(CoreError::FailedToPrepareActiveData(
                "This schedule has NO staffs".to_string(),
            ));
        }
        for staff in &self.staffs {
            if staff.segments.is_empty() {
                return Err(CoreError::FailedToPrepareActiveData(format!(
                    "The staff `{}` has NO segments",
                    staff.staff_name,
                )));
            }
        }
        Ok(())
    }

    fn sort_staffs_and_segments(&mut self) {
        self.sort_staffs();
        for staff in &mut self.staffs {
            staff.sort_segments();
        }
    }

    fn sort_staffs(&mut self) {
        self.staffs.sort_by_key(|s| s.get_planned_time().0);
    }
    //  現在時刻を受け取って、やるべきアクションを提示する関数。
    // fn get_current_staff_info(
    //     &self,
    //     current_time_utc: DateTime<Utc>,
    // ) -> Result<&ActiveStaff, CoreError> {
    // }
    // fn get_current_timeline_element(
    //     &self,
    //     current_time_utc: DateTime<Utc>,
    // ) -> Result<&ActiveStaff, CoreError> {
    // }
    // fn get_next_staff_info(
    //     &self,
    //     current_time_utc: DateTime<Utc>,
    // ) -> Result<&ActiveStaff, CoreError> {
    // }
    // fn get_next_timeline_element(
    //     &self,
    //     current_time_utc: DateTime<Utc>,
    // ) -> Result<&ActiveStaff, CoreError> {
    // }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveStaff {
    id: Uuid,
    staff_name: String,
    type_name: TypeName,
    updated_at: Option<DateTime<Utc>>,
    segments: Vec<ActiveTimelineElement>,
    #[serde(skip_serializing)]
    planned_start_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing)]
    planned_end_time: Option<DateTime<Utc>>,
}

impl ActiveStaff {
    fn validate(&self) -> Result<(), CoreError> {
        for element in &self.segments {
            element.validate()?;
        }
        Self::check_duplicates_for_segments(&self.segments)?;
        Ok(())
    }

    fn refresh_cache(&mut self) {
        for sgment in &mut self.segments {
            sgment.refresh_cache();
        }
        let start_time = self
            .segments
            .iter()
            .map(|s| s.get_planned_time().0)
            .min()
            .unwrap(); // ensure_not_emptyを通過済みならpanicはありえない。
        let end_time = self
            .segments
            .iter()
            .map(|s| s.get_planned_time().1)
            .max()
            .unwrap(); // ensure_not_emptyを通過済みならpanicはありえない。
        self.planned_start_time = Some(start_time);
        self.planned_end_time = Some(end_time);
    }
    fn sort_segments(&mut self) {
        self.segments.sort_by_key(|s| s.get_planned_time().0);
    }

    fn check_duplicates_for_segments(segments: &[ActiveTimelineElement]) -> Result<(), CoreError> {
        for w in segments.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);
            let (prev_end_time, next_start_time) =
                (prev.get_planned_time().1, next.get_planned_time().0);
            if prev_end_time == next_start_time {
                continue;
            }
            return Err(CoreError::FailedToPrepareActiveData(format!(
                "Duplication or Blank Time is detected between `id: {}` and `id: {}`",
                prev.get_id(),
                next.get_id() // 「1秒だけ重なっている」場合と「1時間空いている」場合でエラーメッセージを分けることを検討しよう
            )));
        }
        Ok(())
    }
    fn get_planned_time(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        let (start_time, end_time) = (self.planned_start_time, self.planned_end_time);
        match (start_time, end_time) {
            (Some(s), Some(e)) => (s, e),
            _ => {
                let start_time = self
                    .segments
                    .iter()
                    .map(|s| s.get_planned_time().0)
                    .min()
                    .unwrap(); // ensure_not_emptyを通過済みならpanicはありえないe。
                let end_time = self
                    .segments
                    .iter()
                    .map(|s| s.get_planned_time().1)
                    .max()
                    .unwrap(); // ensure_not_emptyを通過済みならpanicはありえない。
                (start_time, end_time)
            }
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase", tag = "type"/* <-typeというキーにsegmentかbufferかを保存する */)]
pub enum ActiveTimelineElement {
    Segment(ActiveSegment),
    Buffer(ActiveBuffer),
}
impl ActiveTimelineElement {
    fn get_planned_time(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        match self {
            ActiveTimelineElement::Segment(s) => (s.planned_start_time, s.planned_end_time),
            ActiveTimelineElement::Buffer(b) => (b.planned_start_time, b.planned_end_time),
        }
    }
    fn get_id(&self) -> Uuid {
        match self {
            ActiveTimelineElement::Segment(s) => s.id,
            ActiveTimelineElement::Buffer(b) => b.id,
        }
    }
    fn validate(&self) -> Result<(), CoreError> {
        match self {
            ActiveTimelineElement::Segment(s) => s.validate(),
            ActiveTimelineElement::Buffer(b) => b.validate(),
        }
    }
    fn refresh_cache(&mut self) {
        if let ActiveTimelineElement::Segment(s) = self {
            s.refresh_cache();
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSegment {
    id: Uuid,
    segment_name: String,
    note: Option<String>,
    planned_start_time: DateTime<Utc>,
    planned_end_time: DateTime<Utc>,
    actual_start_time: Option<DateTime<Utc>>,
    actual_end_time: Option<DateTime<Utc>>,
    #[serde(skip_serializing)]
    delay_milseconds: Option<i64>,
    delay_reason: Option<String>,
    segment_status: SegmentStatus,
    updated_at: Option<DateTime<Utc>>,
    tasks: Vec<ActiveTask>, // empty許容である点に注意！
}
impl ActiveSegment {
    fn validate(&self) -> Result<(), CoreError> {
        if self.planned_start_time > self.planned_end_time {
            return Err(CoreError::FailedToPrepareActiveData(format!(
                "Planned time shecule in the segment: 'name:{}, id:{}' is invalid. The start time is {}, but the end time is {}.",
                self.segment_name, self.id, self.planned_start_time, self.planned_end_time
            )));
        }
        Ok(())
    }
    fn refresh_cache(&mut self) {
        if let Some(a) = self.actual_end_time {
            // 遅延したら正の値、早く終われば負の値
            self.delay_milseconds = Some((a - self.planned_end_time).num_milliseconds())
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveBuffer {
    id: Uuid,
    buffer_name: Option<String>,
    planned_start_time: DateTime<Utc>,
    planned_end_time: DateTime<Utc>,
    actual_start_time: Option<DateTime<Utc>>,
    actual_end_time: Option<DateTime<Utc>>,
}
impl ActiveBuffer {
    fn validate(&self) -> Result<(), CoreError> {
        if self.planned_start_time > self.planned_end_time {
            return Err(CoreError::FailedToPrepareActiveData(format!(
                "Planned time shecule in the buffer: 'id:{}' is invalid. The start time is {}, but the end time is {}.",
                self.id, self.planned_start_time, self.planned_end_time
            )));
        }
        Ok(())
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveTask {
    id: Uuid,
    active_segment_id: Uuid,
    title: String,
    note: Option<String>,
    task_status: TaskStatus,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum TypeName {
    LimitedExpress,
    RapidExpress,
    Express,
    SemiExpress,
    Local,
    Extra,
    Other(String),
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum SegmentStatus {
    Incompleted,
    Completed,
    Canceled,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Incompleted,
    Completed,
    Canceled,
}

#[cfg(test)]
pub struct ActiveSegmentBuilder {
    id: Uuid,
    name: String,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    actual_end: Option<DateTime<Utc>>,
}
#[cfg(test)]
impl ActiveSegmentBuilder {
    /// 1. デフォルトの「正常な状態」で初期化
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name: "テスト区間".to_string(),
            start: now,
            end: now + chrono::Duration::minutes(20),
            actual_end: None,
        }
    }

    /// 2. 特定の値を上書きするメソッド群
    pub fn with_name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }

    pub fn with_times(mut self, start: DateTime<Utc>, end: DateTime<Utc>) -> Self {
        self.start = start;
        self.end = end;
        self
    }

    /// 3. 「遅延が発生した」という状況をセマンティックに表現
    pub fn with_delay(mut self, minutes: i64) -> Self {
        self.actual_end = Some(self.end + chrono::Duration::minutes(minutes));
        self
    }

    /// 4. 最終的な構造体を組み立てる
    pub fn build(self) -> ActiveSegment {
        ActiveSegment {
            id: self.id,
            segment_name: self.name,
            note: None,
            planned_start_time: self.start,
            planned_end_time: self.end,
            actual_start_time: Some(self.start), // 簡略化のため開始は同時刻
            actual_end_time: self.actual_end,
            delay_milseconds: None, // cacheで計算される
            delay_reason: None,
            segment_status: SegmentStatus::Incompleted,
            updated_at: None,
            tasks: vec![],
        }
    }
}
#[cfg(test)]
impl Default for ActiveSegmentBuilder {
    fn default() -> Self {
        Self::new()
    }
}
#[test]
fn test_segment_delay_calculation() {
    // 「15分遅延したセグメント」という意図が一行で伝わる
    let mut segment = ActiveSegmentBuilder::default()
        .with_name("東京〜品川")
        .with_delay(15)
        .build();

    segment.refresh_cache();

    // 15分 = 900,000ミリ秒
    assert_eq!(segment.delay_milseconds, Some(900_000));
}

/// リファクタリング案
/// 構造体
/// 1. JSONそのままの生オブジェクト
/// 2. 検査を走らせた正確なオブジェクト
/// 3. 編集・新規作成用ビルダー
/// 
/// 関数
/// 1. 生オブジェクトから正確なオブジェクトへのパーサー
/// 
/// 質問事項
/// 1. Enumを用いずにtraitを用いて共通化すると、取りうる値をすべて網羅できない可能性があるが大丈夫か？確実に固定ならEnum、将来拡張する可能性があればtrait
/// 2. 名前空間を区切るために構造体を作るくらいならmodに切り出すべきではないかそのとおり。
/// 
/// 
/// アンチテーゼ：ビルダーは本当に必要か？
// 「3. 編集・新規作成用ビルダー」

// 指摘: Rust では構造体の更新記法（..base）や、単純な new メソッドが強力だ。もし「正確なオブジェクト」が完成された後で一部を書き換えたいなら、ビルダーという「別キャラ」を登場させるよりも、**「不変なデータを元に、一部だけ変えた新しい不変データを生成する関数」**を用意する方が、所有権の扱いが楽になることが多いんだ。
// // --- 抽象（Trait） ---
// pub trait ScheduleComponent {
//     fn validate(&self) -> Result<(), CoreError>;
//     fn time_range(&self) -> (DateTime<Utc>, DateTime<Utc>);
// }

// // --- データの器（純粋なデータ） ---
// pub struct ValidatedStaff {
//     id: Uuid,
//     name: String,
//     segments: Vec<Box<dyn ScheduleComponent>>, // OCP: トレイトで抽象化
//     planned_start: DateTime<Utc>, // キャッシュではなく「確定した事実」
// }

// // --- ビジネスロジック（SRP: 変換と検証に特化） ---
// pub struct StaffFactory;
// impl StaffFactory {
//     pub fn create_from_raw(raw: RawStaff) -> Result<ValidatedStaff, CoreError> {
//         // ここでソート、検証、計算をすべて行い、
//         // 不整合があればこの時点で弾く（Parse, don't validate）
//     }
// }

// // --- models.rs (構造体) ---
// pub struct RawActiveSchedule { ... } // JSONパース用
// pub struct ActiveSchedule { ... }    // 検証済み・計算済み（フィールドはpubにしない）

// // --- parser.rs (mod) ---
// // 生オブジェクトから正確なオブジェクトへの変換
// pub fn parse_schedule(raw: RawActiveSchedule) -> Result<ActiveSchedule, CoreError> {
//     // 1. ソート
//     // 2. 重複チェック（バリデーション）
//     // 3. キャッシュ計算
//     // 4. すべてOKなら ActiveSchedule を組み立てて返す
// }

// // --- logic.rs (mod) ---
// // 状態を書き換えずに「次のアクション」を計算する純粋関数
// pub fn get_next_action(schedule: &ActiveSchedule, now: DateTime<Utc>) -> Action { ... }