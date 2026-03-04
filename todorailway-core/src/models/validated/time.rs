use crate::error::{CoreError, ValidationError};
use chrono::{DateTime, Utc};
/// 学習メモ: フィールドが多すぎるならそれは複数の責任を負っている証拠かも？構造体の分割を検討しよう。
#[derive(Debug, Clone)]
pub struct ValidatedTimeRange {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ValidatedTimeManager {
    planned: ValidatedTimeRange,
    actual: Option<ValidatedTimeRange>,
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

impl ValidatedTimeRange {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, CoreError> {
        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end }.into());
        }
        Ok(Self { start, end })
    }

    // ----------------------
    // Raw書き出し
    // ----------------------
    // self -> (start, end)
    pub fn into_raw(self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.start, self.end)
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn start_and_end(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.start, self.end)
    }

    // ----------------------
    // セッター
    // ----------------------
    pub fn set_start(&mut self, start: DateTime<Utc>) -> Result<(), CoreError> {
        let end = self.end;

        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end }.into());
        };

        self.start = start;
        Ok(())
    }

    pub fn set_end(&mut self, end: DateTime<Utc>) -> Result<(), CoreError> {
        let start = self.start;

        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end }.into());
        };

        self.end = end;
        Ok(())
    }

    // ----------------------
    // その他公開関数
    // ----------------------
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.start <= now && now < self.end
    }
}

impl ValidatedTimeManager {
    // ----------------------
    // コンストラクター
    // ----------------------
    pub fn new(
        planned: ValidatedTimeRange,
        actual: Option<ValidatedTimeRange>,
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
    pub fn into_raw(self) -> TimeManagerRawParts {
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
    pub fn planned(&self) -> &ValidatedTimeRange {
        &self.planned
    }
    pub fn actual(&self) -> Option<&ValidatedTimeRange> {
        self.actual.as_ref()
    }
    pub fn delay_reason(&self) -> Option<&str> {
        self.delay_reason.as_deref()
    }

    // ----------------------
    // セッター
    // ----------------------
    pub fn set_actual(&mut self, actual: ValidatedTimeRange) {
        self.actual = Some(actual);
    }

    pub fn set_delay_reason(
        &mut self,
        reason: impl Into<String>, /*&strでもStringでも大丈夫！*/
    ) {
        self.delay_reason = Some(reason.into());
    }

    pub fn clear_delay_reason(&mut self) {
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
        let validated_time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 14, 0, 0).unwrap(),
        );
        let too_short_time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
        );
        let not_consistent_time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 10, 0, 0).unwrap(),
        );

        assert!(validated_time_range.is_ok());
        assert!(matches!(
            too_short_time_range,
            Err(CoreError::ValidationError(
                ValidationError::InvalidTimeRange { .. }
            ))
        ));
        assert!(matches!(
            not_consistent_time_range,
            Err(CoreError::ValidationError(
                ValidationError::InvalidTimeRange { .. }
            ))
        ));
    }
}
