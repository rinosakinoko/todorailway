use std::ops::Add;

use chrono::TimeDelta;

use crate::edit_session::models::validated::error::ValidatedTimeDeltaError;

const MAX_TIMEDELTA: TimeDelta = TimeDelta::hours(24);

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub struct ValidatedTimeDelta(TimeDelta);
impl ValidatedTimeDelta {
    pub fn new(delta: TimeDelta) -> Result<Self, ValidatedTimeDeltaError> {
        if delta <= TimeDelta::zero() {
            Err(ValidatedTimeDeltaError::NotPositive)
        } else if delta > MAX_TIMEDELTA {
            Err(ValidatedTimeDeltaError::TooLong)
        } else {
            Ok(Self(delta))
        }
    }

    pub fn as_time_delta(&self) -> TimeDelta {
        self.0
    }
}
impl Add for ValidatedTimeDelta {
    type Output = Result<ValidatedTimeDelta, ValidatedTimeDeltaError>;

    fn add(self, rhs: Self) -> Self::Output {
        ValidatedTimeDelta::new(self.0 + rhs.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_time_delta_accepted() {
        let delta = TimeDelta::seconds(10);
        let positive_delta = ValidatedTimeDelta::new(delta).unwrap();
        assert_eq!(positive_delta.as_time_delta(), delta);
    }

    #[test]
    fn negative_time_delta_rejected() {
        let negative_delta = TimeDelta::seconds(-10);
        assert!(matches!(
            ValidatedTimeDelta::new(negative_delta),
            Err(ValidatedTimeDeltaError::NotPositive)
        ));
    }

    #[test]
    fn zero_time_delta_rejected() {
        let zero_delta = TimeDelta::zero();
        assert!(matches!(
            ValidatedTimeDelta::new(zero_delta),
            Err(ValidatedTimeDeltaError::NotPositive)
        ));
    }

    #[test]
    fn too_long_time_delta_rejected() {
        let too_long_delta = TimeDelta::hours(24) + TimeDelta::seconds(1);
        assert!(matches!(
            ValidatedTimeDelta::new(too_long_delta),
            Err(ValidatedTimeDeltaError::TooLong)
        ));
    }
}
