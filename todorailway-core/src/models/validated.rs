use std::ops::Deref;

use crate::{
    error::ValidationError,
    models::common::{SegmentStatus, TaskStatus, TimeManager, TimeRange, TypeName},
};
use chrono::{DateTime, Utc};
use nonempty::NonEmpty;
use uuid::Uuid;

// 検討メモ

// 1. 時間の扱いイムゾーン情報を持ち、UI上では現地時間で表示する
// 1つのValidatedScheduleの最大時間は24時間

// 2. 型
// Raw系はJSONからそのま
// すべてDateTime<Utc>で扱う
// Raw系はJSONデータそのままの型
// Validated系は検証済み確定版としての型
// Editing系は編集中の型
// Running系は運行中の型
// 型変換の際は、必ずValidatedを介して行う。つまり、parse系関数は必ず、引数か戻り値どちらかにValidated系が含まれる。

// Running: ValidatedSchedule を .clone() して内部に保持。実績（Actual）は、そのコピーの中の TimeManager を直接書き換える。

// Editing: ValidatedSchedule を元に、フィールドがすべて Option や String になっている「編集用バッファ（EditingSchedule）」を作り、保存ボタンを押した時に再び validate_schedule_from_raw のような検問所を通す。

// 以下のような特徴を使い分けようぜって感じ
// 項目,内包 (Ownership / Clone),読み取り (Reference / Arc)
// 整合性,計画を「今この瞬間のコピー」として固定できる。,常に最新の「マスター計画」を参照できる。
// 柔軟性,Running中に計画自体を自由に書き換えられる。,計画を書き換えるには複雑な差分管理が必要。
// コスト,メモリ使用量が2倍になる。,メモリ効率は最高だが、ライフタイム管理が大変。
// 安全性,実行中のミスが元の計画を汚染しない。,誤って共有データを変えるリスク（Arcなら防げる）。

// ============================================
// ========== 2. Validated data type ==========
// ============================================
#[derive(Debug, Clone)]
pub struct ValidatedSchedule {
    id: Uuid,
    schedule_name: String,
    note: Option<String>,
    is_archived: bool,
    updated_at: Option<DateTime<Utc>>,
    train_paths: NonEmpty<ValidatedTrainPath>,
    planned_time_range: TimeRange,
}

#[derive(Debug, Clone)]
pub struct ValidatedTrainPath {
    id: Uuid,
    train_path_name: String,
    type_name: TypeName,
    updated_at: Option<DateTime<Utc>>,
    timeline_elements: NonEmpty<ValidatedTimelineElement>,
    planned_time_range: TimeRange,
}

#[derive(Debug, Clone)]
pub enum ValidatedTimelineElement {
    Segment(ValidatedSegment),
    Buffer(ValidatedBuffer),
}

#[derive(Debug, Clone)]
pub struct ValidatedSegment {
    id: Uuid,
    segment_name: String,
    note: Option<String>,
    time_manager: TimeManager,
    segment_status: SegmentStatus,
    updated_at: Option<DateTime<Utc>>,
    tasks: Vec<ValidatedTask>, // empty許容である点に注意！
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: Uuid,
    buffer_name: Option<String>,
    time_range: TimeRange,
}

#[derive(Debug, Clone)]
pub struct ValidatedTask {
    id: Uuid,
    title: String,
    note: Option<String>,
    task_status: TaskStatus,
    category_tag: Option<i32>, // 準備工事
    updated_at: Option<DateTime<Utc>>,
}

// ======================================================
// ========== 2.1. Validated data type methods ==========
// ======================================================

impl ValidatedSchedule {
    pub fn try_new(
        id: Uuid,
        schedule_name: String,
        note: Option<String>,
        is_archived: bool,
        updated_at: Option<DateTime<Utc>>,
        mut train_paths: Vec<ValidatedTrainPath>,
    ) -> Result<Self, ValidationError> {
        Self::format_train_paths(&mut train_paths)?;
        let train_paths =
            NonEmpty::from_vec(train_paths).ok_or(ValidationError::EmptySchedule {
                schedule_name: schedule_name.clone(),
            })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = train_paths.first().planned_time_range().start_and_end().0;
        let end = train_paths.last().planned_time_range().start_and_end().1;

        if (end - start).num_hours() > 24 {
            return Err(ValidationError::TooLongSchedule { start, end });
        }

        let planned_time_range = TimeRange::new(start, end)?;
        Ok(Self {
            id,
            schedule_name,
            note,
            is_archived,
            updated_at,
            train_paths,
            planned_time_range,
        })
    }
    pub fn train_paths(&self) -> &NonEmpty<ValidatedTrainPath> {
        &self.train_paths
    }

    fn format_train_paths(train_paths: &mut [ValidatedTrainPath]) -> Result<(), ValidationError> {
        train_paths.sort_by_key(|s| s.planned_time_range().start_and_end().0);

        for w in train_paths.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, next_start) = (
                prev.planned_time_range().start_and_end().1,
                next.planned_time_range().start_and_end().0,
            );

            if prev_end <= next_start {
                // train_path同士の空白時間は許容
                continue;
            }

            return Err(ValidationError::NotConsistentSchedule {
                prev_end,
                next_start,
            });
        }
        Ok(())
    }
}

impl ValidatedTrainPath {
    pub fn try_new(
        id: Uuid,
        train_path_name: String,
        type_name: TypeName,
        updated_at: Option<DateTime<Utc>>,
        mut timeline_elements: Vec<ValidatedTimelineElement>,
    ) -> Result<Self, ValidationError> {
        Self::format_timeline_elements(&mut timeline_elements)?;
        let timeline_elements =
            NonEmpty::from_vec(timeline_elements).ok_or(ValidationError::EmptyTrainPath {
                train_path_name: train_path_name.clone(),
            })?;

        // ソート済みだから最初の要素の開始時間、最後の要素の終了時間を取得するだけで足る
        let start = timeline_elements
            .first()
            .planned_time_range()
            .start_and_end()
            .0;
        let end = timeline_elements
            .last()
            .planned_time_range()
            .start_and_end()
            .1;

        let planned_time_range = TimeRange::new(start, end)?;

        Ok(Self {
            id,
            train_path_name,
            type_name,
            updated_at,
            timeline_elements,
            planned_time_range,
        })
    }
    pub fn train_path_name(&self) -> &str {
        &self.train_path_name
    }
    pub fn timeline_elements(&self) -> &NonEmpty<ValidatedTimelineElement> {
        &self.timeline_elements
    }
    fn format_timeline_elements(
        timeline_elements: &mut [ValidatedTimelineElement],
    ) -> Result<(), ValidationError> {
        // start_timeが同一なものが複数生成されることは論理的にありえない理由
        // 1. TimeRangeでstartとendが同一でないことを保証。
        // 2. prev_end == next_startでない場合はすべてエラーになる。
        // 2つの要素のstart_timeが同一である場合、前の要素がstart_time=end_timeでないと2.を満たさないが、start_time=end_timeを満たすと、1.に違反するため。
        // だから、sort_by_keyを使っても大丈夫なのだ。
        timeline_elements.sort_by_key(|s| s.planned_time_range().start_and_end().0);

        for w in timeline_elements.windows(2) {
            // 学習メモ: イテレータのwindowsは、引数のusize分だけ要素を借用する。SQLのwindowsにも似てる？
            let (prev, next) = (&w[0], &w[1]);

            let (prev_end, next_start) = (
                prev.planned_time_range().start_and_end().1,
                next.planned_time_range().start_and_end().0,
            );

            if prev_end == next_start {
                continue;
            }

            return Err(ValidationError::NotConsistentTrainPath {
                prev_end,
                next_start,
            });
        }
        Ok(())
    }
    pub fn planned_time_range(&self) -> &TimeRange {
        &self.planned_time_range
    }
}
impl ValidatedTimelineElement {
    pub fn planned_time_range(&self) -> &TimeRange {
        match self {
            ValidatedTimelineElement::Segment(s) => s.time_manager.planned(),
            ValidatedTimelineElement::Buffer(b) => &b.time_range,
        }
    }
    pub fn id(&self) -> Uuid {
        match self {
            ValidatedTimelineElement::Segment(s) => s.id,
            ValidatedTimelineElement::Buffer(b) => b.id,
        }
    }
    pub fn name(&self) -> Option<&str> {
        let name = match self {
            ValidatedTimelineElement::Segment(s) => Some(s.segment_name.as_str()),
            ValidatedTimelineElement::Buffer(b) => b.buffer_name.as_deref(), // as_derefとは？
        };
        name
    }
}
impl ValidatedSegment {
    pub fn new(
        id: Uuid,
        segment_name: String,
        note: Option<String>,
        time_manager: TimeManager,
        segment_status: SegmentStatus,
        updated_at: Option<DateTime<Utc>>,
        tasks: Vec<ValidatedTask>, // empty許容である点に注意！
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

impl ValidatedBuffer {
    pub fn new(id: Uuid, buffer_name: Option<String>, time_range: TimeRange) -> Self {
        Self {
            id,
            buffer_name,
            time_range,
        }
    }
}

impl ValidatedTask {
    pub fn new(
        id: Uuid,
        title: String,
        note: Option<String>,
        task_status: TaskStatus,
        category_tag: Option<i32>, // 準備工事
        updated_at: Option<DateTime<Utc>>,
    ) -> Self {
        Self {
            id,
            title,
            note,
            task_status,
            category_tag,
            updated_at,
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
}
