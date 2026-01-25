use crate::{
    error::CoreError,
    models::{common::*, error::ModelConstructError},
};
use chrono::{DateTime, NaiveDate, Utc};
use nonempty::NonEmpty;
use uuid::Uuid;
// ============================================
// ========== 2. Validated data type ==========
// ============================================
#[derive(Debug, Clone)]
pub struct ActiveSchedule {
    id: Uuid,
    schedule_name: String,
    note: Option<String>,
    active_date: NaiveDate,
    updated_at: Option<DateTime<Utc>>,
    staffs: NonEmpty<ActiveStaff>,
}

#[derive(Debug, Clone)]
pub struct ActiveStaff {
    id: Uuid,
    staff_name: String,
    type_name: TypeName,
    updated_at: Option<DateTime<Utc>>,
    segments: NonEmpty<ActiveTimelineElement>,
    planned_time_range: TimeRange,
}

#[derive(Debug, Clone)]
pub enum ActiveTimelineElement {
    Segment(ActiveSegment),
    Buffer(ActiveBuffer),
}

#[derive(Debug, Clone)]
pub struct ActiveSegment {
    id: Uuid,
    segment_name: String,
    note: Option<String>,
    time_manager: TimeManager,
    segment_status: SegmentStatus,
    updated_at: Option<DateTime<Utc>>,
    tasks: Vec<ActiveTask>, // empty許容である点に注意！
}

#[derive(Debug, Clone)]
pub struct ActiveBuffer {
    id: Uuid,
    buffer_name: Option<String>,
    time_range: TimeRange,
}

#[derive(Debug, Clone)]
pub struct ActiveTask {
    id: Uuid,
    active_segment_id: Uuid,
    title: String,
    note: Option<String>,
    task_status: TaskStatus,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
}

/// 学習メモ: フィールドが多すぎるならそれは複数の責任を負っている証拠かも？構造体の分割を検討しよう。
#[derive(Debug, Clone)]
pub struct TimeRange {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct TimeManager {
    planned: TimeRange,
    actual: Option<TimeRange>,
    delay_millisec: Option<i64>,
    delay_reason: Option<String>,
}

// ======================================================
// ========== 2.1. Validated data type methods ==========
// ======================================================

impl ActiveSchedule {
    pub fn try_new(
        id: Uuid,
        schedule_name: String,
        note: Option<String>,
        active_date: NaiveDate,
        updated_at: Option<DateTime<Utc>>,
        staffs: Vec<ActiveStaff>,
    ) -> Result<Self, CoreError> {
        unimplemented!()
    }
}

impl ActiveStaff {
    pub fn try_new(
        id: Uuid,
        staff_name: String,
        type_name: TypeName,
        updated_at: Option<DateTime<Utc>>,
        mut segments: Vec<ActiveTimelineElement>,
    ) -> Result<Self, ModelConstructError> {
        Self::format_segments(&mut segments)?;
        let segments = NonEmpty::from_vec(segments).ok_or(ModelConstructError::EmptyStaff {
            staff_name: staff_name.clone(),
        })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = segments.first().get_planned().get_start_and_end().0;
        let end = segments.last().get_planned().get_start_and_end().1;

        let planned_time_range = TimeRange::new(start, end)?;

        Ok(Self {
            id,
            staff_name,
            type_name,
            updated_at,
            segments,
            planned_time_range,
        })
    }

    fn format_segments(segments: &mut [ActiveTimelineElement]) -> Result<(), ModelConstructError> {
        // start_timeが同一なものが複数生成されることは論理的にありえない理由
        // 1. TimeRangeでstartとendが同一でないことを保証。
        // 2. prev_end == next_startでない場合はすべてエラーになる。
        // 2つの要素のstart_timeが同一である場合、前の要素がstart_time=end_timeでないと2.を満たさないが、start_time=end_timeを満たすと、1.に違反するため。
        // だから、sort_by_keyを使っても大丈夫なのだ。
        segments.sort_by_key(|s| s.get_planned().get_start_and_end().0);

        for w in segments.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, next_start) = (
                prev.get_planned().get_start_and_end().1,
                next.get_planned().get_start_and_end().0,
            );

            if prev_end == next_start {
                continue;
            }

            return Err(ModelConstructError::NotConsistentTimeline {
                prev_end,
                next_start,
            });
        }
        Ok(())
    }
}
impl ActiveTimelineElement {
    pub fn get_planned(&self) -> &TimeRange {
        match self {
            ActiveTimelineElement::Segment(s) => s.time_manager.get_planned(),
            ActiveTimelineElement::Buffer(b) => &b.time_range,
        }
    }
    pub fn get_id(&self) -> Uuid {
        match self {
            ActiveTimelineElement::Segment(s) => s.id,
            ActiveTimelineElement::Buffer(b) => b.id,
        }
    }
}
impl ActiveSegment {
    pub fn new(
        id: Uuid,
        segment_name: String,
        note: Option<String>,
        time_manager: TimeManager,
        segment_status: SegmentStatus,
        updated_at: Option<DateTime<Utc>>,
        tasks: Vec<ActiveTask>, // empty許容である点に注意！
    ) -> Self {
        Self {
            id,
            segment_name,
            note,
            time_manager,
            segment_status,
            updated_at,
            tasks,
        }
    }
}

impl ActiveBuffer {
    pub fn new(id: Uuid, buffer_name: Option<String>, time_range: TimeRange) -> Self {
        Self {
            id,
            buffer_name,
            time_range,
        }
    }
}

impl ActiveTask {
    pub fn new(
        id: Uuid,
        active_segment_id: Uuid, // 将来的には紐づけなしの独立タスクも作ってみる
        title: String,
        note: Option<String>,
        task_status: TaskStatus,
        category_tag: Option<i32>, // 準備工事
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            active_segment_id,
            title,
            note,
            task_status,
            category_tag,
            updated_at,
        }
    }
}

impl TimeRange {
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, ModelConstructError> {
        if start >= end {
            return Err(ModelConstructError::InvalidTimeRange { start, end });
        }

        Ok(Self { start, end })
    }

    pub fn get_start_and_end(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.start, self.end)
    }
}

impl TimeManager {
    pub fn new(
        planned: TimeRange,
        actual: Option<TimeRange>,
        delay_reason: Option<String>,
    ) -> Self {
        let mut manager = Self {
            planned,
            actual,
            delay_millisec: None,
            delay_reason,
        };

        manager.calc_and_cache_delay_millisec();
        manager
    }

    /// 早く終われば、delay_millisecは負になる
    pub fn update_actual(&mut self, actual: TimeRange) {
        self.actual = Some(actual);
        self.calc_and_cache_delay_millisec();
    }

    pub fn get_reason(&self) -> Option<&str> {
        self.delay_reason.as_deref()
    }

    pub fn overwrite_reason(
        &mut self,
        reason: impl Into<String>, /*&strでもStringでも大丈夫！*/
    ) {
        self.delay_reason = Some(reason.into());
    }

    pub fn clear_reason(&mut self) {
        self.delay_reason = None;
    }

    pub fn get_planned(&self) -> &TimeRange {
        &self.planned
    }

    pub fn get_actual(&self) -> Option<&TimeRange> {
        self.actual.as_ref()
    }

    fn calc_and_cache_delay_millisec(&mut self) {
        self.delay_millisec = self
            .actual
            .as_ref()
            .map(|actual| (actual.end - self.planned.end).num_milliseconds());
    }
}
