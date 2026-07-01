use std::ops::Add;

use chrono::TimeDelta;

use crate::edit_session::models::validated::error::PositiveTimeDeltaError;

const MAX_TIMEDELTA: TimeDelta = TimeDelta::hours(24);

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct PositiveTimeDelta(TimeDelta);
impl PositiveTimeDelta {
    pub fn new(delta: TimeDelta) -> Result<Self, PositiveTimeDeltaError> {
        if delta <= TimeDelta::zero() {
            Err(PositiveTimeDeltaError::NotPositive)
        } else if delta > MAX_TIMEDELTA {
            Err(PositiveTimeDeltaError::TooLongTimeDelta)
        } else {
            Ok(Self(delta))
        }
    }

    pub fn calc<F>(&mut self, f: F) -> Result<TimeDelta, PositiveTimeDeltaError>
    where
        F: FnOnce(TimeDelta) -> TimeDelta,
    {
        let new_delta = f(self.0);
        if new_delta <= TimeDelta::zero() {
            Err(PositiveTimeDeltaError::NotPositive)
        } else if new_delta > MAX_TIMEDELTA {
            Err(PositiveTimeDeltaError::TooLongTimeDelta)
        } else {
            self.0 = new_delta;
            Ok(new_delta)
        }
    }

    pub fn as_time_delta(&self) -> TimeDelta {
        self.0
    }
}
impl Add for PositiveTimeDelta {
    type Output = Result<PositiveTimeDelta, PositiveTimeDeltaError>;

    fn add(self, rhs: Self) -> Self::Output {
        PositiveTimeDelta::new(self.0 + rhs.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_time_delta_accepted() {
        let delta = TimeDelta::seconds(10);
        let positive_delta = PositiveTimeDelta::new(delta).unwrap();
        assert_eq!(positive_delta.as_time_delta(), delta);
    }

    #[test]
    fn negative_time_delta_rejected() {
        let negative_delta = TimeDelta::seconds(-10);
        assert!(matches!(
            PositiveTimeDelta::new(negative_delta),
            Err(PositiveTimeDeltaError::NotPositive)
        ));
    }

    #[test]
    fn zero_time_delta_rejected() {
        let zero_delta = TimeDelta::zero();
        assert!(matches!(
            PositiveTimeDelta::new(zero_delta),
            Err(PositiveTimeDeltaError::NotPositive)
        ));
    }

    #[test]
    fn too_long_time_delta_rejected() {
        let too_long_delta = TimeDelta::hours(24) + TimeDelta::seconds(1);
        assert!(matches!(
            PositiveTimeDelta::new(too_long_delta),
            Err(PositiveTimeDeltaError::TooLongTimeDelta)
        ));
    }

    #[test]
    fn calc_positive_time_delta() {
        let mut positive_delta = PositiveTimeDelta::new(TimeDelta::seconds(10)).unwrap();
        let new_delta = positive_delta.calc(|d| d + TimeDelta::seconds(5)).unwrap();
        assert_eq!(new_delta, TimeDelta::seconds(15));
        assert_eq!(positive_delta.as_time_delta(), TimeDelta::seconds(15));
    }

    #[test]
    fn calc_negative_time_delta_rejected() {
        let mut positive_delta = PositiveTimeDelta::new(TimeDelta::seconds(10)).unwrap();
        assert!(matches!(
            positive_delta.calc(|d| d - TimeDelta::seconds(15)),
            Err(PositiveTimeDeltaError::NotPositive)
        ));
        assert_eq!(positive_delta.as_time_delta(), TimeDelta::seconds(10));
    }

    #[test]
    fn calc_zero_time_delta_rejected() {
        let mut positive_delta = PositiveTimeDelta::new(TimeDelta::seconds(10)).unwrap();
        assert!(matches!(
            positive_delta.calc(|d| d - TimeDelta::seconds(10)),
            Err(PositiveTimeDeltaError::NotPositive)
        ));
        assert_eq!(positive_delta.as_time_delta(), TimeDelta::seconds(10));
    }

    #[test]
    fn calc_too_long_time_delta_rejected() {
        let mut positive_delta = PositiveTimeDelta::new(TimeDelta::seconds(1)).unwrap();
        assert!(matches!(
            positive_delta.calc(|d| d + TimeDelta::hours(24)),
            Err(PositiveTimeDeltaError::TooLongTimeDelta)
        ));
        assert_eq!(positive_delta.as_time_delta(), TimeDelta::seconds(1));
    }
}
