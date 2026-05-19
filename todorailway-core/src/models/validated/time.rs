use crate::models::validated::{error::ValidationError, ValidatedModelError};
use chrono::{DateTime, Utc};
/// 学習メモ: フィールドが多すぎるならそれは複数の責任を負っている証拠かも？構造体の分割を検討しよう。
#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ValidatedTimeRange {
    start: DateTime<Utc>,
    end: DateTime<Utc>,
}

impl ValidatedTimeRange {
    // ----------------------
    // コンストラクター
    // ----------------------
    /**
    ## Errors
    - `start`が`end`と同じかそれよりも未来の日時であれば、`ValidationError::InvalidTimeRange`エラーを返す。
        */
    pub fn new(start: DateTime<Utc>, end: DateTime<Utc>) -> Result<Self, ValidatedModelError> {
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
    // その他公開関数
    // ----------------------
    pub fn is_active(&self, now: DateTime<Utc>) -> bool {
        self.start <= now && now < self.end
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
    fn time_range_succeeds() {
        let validated_time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 14, 0, 0).unwrap(),
        );
        assert!(validated_time_range.is_ok());
    }

    #[test]
    fn same_start_and_end_fails() {
        let validated_time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
        );
        assert!(matches!(
            validated_time_range,
            Err(ValidatedModelError::ValidationError(
                ValidationError::InvalidTimeRange { .. }
            ))
        ));
    }

    #[test]
    fn ends_before_start_fails() {
        let not_consistent_time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 10, 0, 0).unwrap(),
        );

        assert!(matches!(
            not_consistent_time_range,
            Err(ValidatedModelError::ValidationError(
                ValidationError::InvalidTimeRange { .. }
            ))
        ));
    }

    #[test]
    fn is_active_works() {
        let time_range = ValidatedTimeRange::new(
            Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap(),
            Utc.with_ymd_and_hms(2026, 1, 1, 14, 0, 0).unwrap(),
        )
        .unwrap();

        assert!(!time_range.is_active(Utc.with_ymd_and_hms(2026, 1, 1, 11, 0, 0).unwrap())); // 開始前
        assert!(time_range.is_active(Utc.with_ymd_and_hms(2026, 1, 1, 12, 0, 0).unwrap())); // 開始時ぴったり
        assert!(time_range.is_active(Utc.with_ymd_and_hms(2026, 1, 1, 13, 0, 0).unwrap())); // 開始後
        assert!(!time_range.is_active(Utc.with_ymd_and_hms(2026, 1, 1, 14, 0, 0).unwrap()));
        // 終了時ぴったり
        assert!(!time_range.is_active(Utc.with_ymd_and_hms(2026, 1, 1, 15, 0, 0).unwrap()));
        // 終了後
    }
}
