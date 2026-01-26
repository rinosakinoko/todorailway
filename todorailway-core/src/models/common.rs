use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::ModelConstructError;
// ===================================
// ========== 3. Other Enum ==========
// ===================================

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

// =====================================
// ========== 4. Utility type ==========
// =====================================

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
    delay_reason: Option<String>,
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
        Self {
            planned,
            actual,
            delay_reason,
        }
    }

    /// 早く終われば、delay_millisecは負になる
    pub fn update_actual(&mut self, actual: TimeRange) {
        self.actual = Some(actual);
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

    fn calc_delay_millisec(&self) -> Option<i64> {
        self.actual
            .as_ref()
            .map(|actual| (actual.end - self.planned.end).num_milliseconds())
    }
}

// ======================================
// ========== 2.2.   functions ==========
// ======================================
