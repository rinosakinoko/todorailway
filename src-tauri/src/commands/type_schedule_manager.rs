use chrono::{DateTime, NaiveDate, Utc};
use serde::Serialize;
use uuid::Uuid;

// 全部pubにしてるけど、しっかりカプセル化しよう！！！

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleForToday {
    id: Uuid,
    schedule_name: String,
    note: Option<String>,
    active_date: NaiveDate,
    is_archived: bool,
    updated_at: Option<DateTime<Utc>>, // 学習メモ：Cargo.toml で`feature = ["serde"]`と書かないと、エラーになるよ！
    staffs: Vec<ActiveStaff>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveStaff {
    id: Uuid,
    staff_name: String,
    type_name: TypeName,
    updated_at: Option<DateTime<Utc>>,
    segments: Vec<ActiveTimelineElement>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum ActiveTimelineElement {
    Segment(ActiveSegment),
    Buffer(ActiveBuffer),
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveSegment {
    id: Uuid,
    segment_name: String,
    note: Option<String>,
    planned_start_time: DateTime<Utc>,
    planned_end_time: DateTime<Utc>,
    actual_start_time: Option<DateTime<Utc>>,
    actual_end_time: Option<DateTime<Utc>>,
    //  delay_minutes: i32, // Rust側ではメソッド（関数）として計算させるか、シリアライズ時のみ計算して含めるのが、より知的な設計です
    delay_reason: Option<String>,
    segment_status: SegmentStatus,
    updated_at: Option<DateTime<Utc>>,
    tasks: Vec<ActiveTask>,
}

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ActiveBuffer {
    id: Uuid,
    buffer_name: Option<String>,
    planned_duration_minutes: i32,
    actual_spent_minutes: Option<i32>,
}

#[derive(Debug, Serialize, Clone)]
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

#[derive(Debug, Serialize, Clone)]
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
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum SegmentStatus {
    Incompleted,
    Completed,
    Canceled,
}
#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Incompleted,
    Completed,
    Canceled,
}
