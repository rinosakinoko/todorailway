use chrono::TimeDelta;

use crate::edit_session::ValidatedTimeDelta;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub(crate) struct PositiveTimeDelta(TimeDelta);
impl PositiveTimeDelta {
    pub(crate) fn new(delta: TimeDelta) -> Option<Self> {
        if delta <= TimeDelta::zero() {
            None
        } else {
            Some(Self(delta))
        }
    }

    pub(crate) fn as_time_delta(&self) -> TimeDelta {
        self.0
    }
}
impl From<ValidatedTimeDelta> for PositiveTimeDelta {
    fn from(validated: ValidatedTimeDelta) -> Self {
        debug_assert!(validated.as_time_delta() > TimeDelta::zero());
        Self(validated.as_time_delta())
    }
}
