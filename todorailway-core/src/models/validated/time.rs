use crate::error::{CoreError, ValidationError};
use chrono::{DateTime, Utc};
/// 学習メモ: フィールドが多すぎるならそれは複数の責任を負っている証拠かも？構造体の分割を検討しよう。
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ValidatedTimeRange {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct ValidatedTimeManager {
    planned: ValidatedTimeRange,
    actual: Option<ValidatedTimeRange>,
    delay_reason: Option<String>,
}

impl ValidatedTimeRange {
    // ----------------------
    // コンストラクター
    // ----------------------
    /**
    ## Errors
    - `start`が`end`と同じかそれよりも未来の日時であれば、`ValidationError::InvalidTimeRange`エラーを返す。
        */
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, CoreError> {
        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end }.into());
        }
        Ok(Self { start, end })
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub fn start(&self) -> DateTime<Utc> {
        self.start
    }
    pub fn end(&self) -> DateTime<Utc> {
        self.end
    }
    pub fn start_and_end(&self) -> (DateTime<Utc>, DateTime<Utc>) {
        (self.start, self.end)
    }

    // ----------------------
    // セッター
    // ----------------------
    ///
    /// ## Errors
    /// - `start`が現在の`end`と同じかそれよりも未来の日時であれば、`ValidationError::InvalidTimeRange`エラーを返す。
    pub fn set_start(&mut self, start: DateTime<Utc>) -> Result<(), CoreError> {
        let end = self.end;

        if start >= end {
            return Err(ValidationError::InvalidTimeRange { start, end }.into());
        };

        self.start = start;
        Ok(())
    }

    ///
    /// ## Errors
    /// - `end`が現在の`start`と同じかそれよりも過去の日時であれば、`ValidationError::InvalidTimeRange`エラーを返す。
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
