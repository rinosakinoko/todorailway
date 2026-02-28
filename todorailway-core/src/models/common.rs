use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::error::{StatusError, ValidationError};
// ===================================
// ========== 3. Other Enum ==========
// ===================================

#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TrainType {
    LimitedExpress,
    RapidExpress,
    Express,
    SemiExpress,
    Local,
    Extra,
    Other(String),
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TimelineElementStatus {
    Idle,
    Running,
    Completed,
    Canceled,
}

impl TimelineElementStatus {
    pub(crate) fn new() -> Self {
        Self::Idle
    }

    pub(crate) fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub(crate) fn is_running(&self) -> bool {
        matches!(self, Self::Running)
    }
    pub(crate) fn is_completed(&self) -> bool {
        matches!(self, Self::Completed)
    }
    pub(crate) fn is_canceled(&self) -> bool {
        matches!(self, Self::Canceled)
    }

    pub(crate) fn transition_to_running(&mut self) -> Result<(), StatusError> {
        if self.is_completed() {
            return Err(StatusError::AlreadyCompletedSegment);
        } else if self.is_canceled() {
            return Err(StatusError::CanceledSegment);
        }
        *self = Self::Running;
        Ok(())
    }
    pub(crate) fn transition_to_completed(&mut self) {
        *self = Self::Completed;
    }
    pub(crate) fn transition_to_canceled(&mut self) {
        *self = Self::Canceled;
    }
}
impl Default for TimelineElementStatus {
    fn default() -> Self {
        Self::new()
    }
}
#[derive(Debug, Serialize, Deserialize, Clone, TS)]
#[ts(export, export_to = "../../src/bindings/common.ts")]
#[serde(rename_all = "camelCase")]
pub enum TaskStatus {
    Idle,
    Completed,
    Canceled,
}
impl TaskStatus {
    pub(crate) fn new() -> Self {
        Self::Idle
    }

    pub(crate) fn is_idle(&self) -> bool {
        matches!(self, Self::Idle)
    }
    pub(crate) fn is_completed(&self) -> bool {
        matches!(self, Self::Completed)
    }
    pub(crate) fn is_canceled(&self) -> bool {
        matches!(self, Self::Canceled)
    }

    pub(crate) fn transition_to_completed(&mut self) {
        *self = Self::Completed;
    }
    pub(crate) fn transition_to_canceled(&mut self) {
        *self = Self::Canceled;
    }
}
impl Default for TaskStatus {
    fn default() -> Self {
        Self::new()
    }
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

#[derive(Debug, Clone)]
pub struct TimeManagerRawParts {
    pub planned_start: DateTime<Utc>,
    pub planned_end: DateTime<Utc>,
    pub actual_start: Option<DateTime<Utc>>,
    pub actual_end: Option<DateTime<Utc>>,
    pub delay_reason: Option<String>,
}

impl TimeRange {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, ValidationError> {
        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end });
        }
        Ok(Self { start, end })
    }

    // ----------------------
    // Raw書き出し
    // ----------------------
    // self -> (start, end)
    pub(crate) fn into_raw(self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.start, self.end)
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn start_and_end(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.start, self.end)
    }

    // ----------------------
    // セッター
    // ----------------------
    pub(crate) fn set_start(&mut self, start: DateTime<Utc>) -> Result<(), ValidationError> {
        let end = self.end;

        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end });
        };

        self.start = start;
        Ok(())
    }

    pub(crate) fn set_end(&mut self, end: DateTime<Utc>) -> Result<(), ValidationError> {
        let start = self.start;

        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end });
        };

        self.end = end;
        Ok(())
    }

    // ----------------------
    // その他公開関数
    // ----------------------
    pub(crate) fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.start <= now && now < self.end
    }
}

impl TimeManager {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub(crate) fn new(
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

    // ----------------------
    // Raw書き出し
    // ----------------------
    pub(crate) fn into_raw(self) -> TimeManagerRawParts {
        let (p_start, p_end) = self.planned.into_raw();
        let actual = self.actual.map(|t| t.into_raw());

        // 学習メモ：返り値が複雑になるのならば、構造体として定義してしまおう。
        TimeManagerRawParts {
            planned_start: p_start,
            planned_end: p_end,
            actual_start: actual.map(|a| a.0),
            actual_end: actual.map(|a| a.1),
            delay_reason: self.delay_reason,
        }
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn planned(&self) -> &TimeRange {
        &self.planned
    }
    pub(crate) fn actual(&self) -> Option<&TimeRange> {
        self.actual.as_ref()
    }
    pub(crate) fn delay_reason(&self) -> Option<&str> {
        self.delay_reason.as_deref()
    }

    // ----------------------
    // セッター
    // ----------------------
    pub(crate) fn set_actual(&mut self, actual: TimeRange) {
        self.actual = Some(actual);
    }

    pub(crate) fn set_delay_reason(
        &mut self,
        reason: impl Into<String>, /*&strでもStringでも大丈夫！*/
    ) {
        self.delay_reason = Some(reason.into());
    }

    pub(crate) fn clear_delay_reason(&mut self) {
        self.delay_reason = None;
    }
}

// ==========================
// ========== test ==========
// ==========================

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn time_range() {
        let validated_time_range = TimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 14, 0, 0).unwrap(),
        );
        let too_short_time_range = TimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
        );
        let not_consistent_time_range = TimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 10, 0, 0).unwrap(),
        );

        assert!(validated_time_range.is_ok());
        assert!(matches!(
            too_short_time_range,
            Err(ValidationError::InvalidTimeRange { .. })
        ));
        assert!(matches!(
            not_consistent_time_range,
            Err(ValidationError::InvalidTimeRange { .. })
        ));
    }
    #[test]
    fn export_bindings() {
        let conf = ts_rs::Config::new();
        // 各構造体の export_all() を呼ぶことで、
        // 依存関係にある型も含めて一気に bindings/ フォルダへ出力されるよ
        TrainType::export_all(&conf).expect("TS bindings export failed");
        TimelineElementStatus::export_all(&conf).expect("TS bindings export failed");
        TaskStatus::export_all(&conf).expect("TS bindings export failed");
    }
}
