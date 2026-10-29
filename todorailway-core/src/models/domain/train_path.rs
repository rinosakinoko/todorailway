use chrono::{DateTime, Utc};
use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::{TrainPathId, TrainType};

use crate::models::{
    checked_mapping::CheckedTrainPathMapping,
    domain::{time::PositiveTimeDelta, timeline_element::TimelineElement},
    CoreRestoreError, TrainPathMapping, TrainPathView,
};

#[derive(Debug, Clone)]
pub(crate) struct TrainPath {
    id: TrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NEVec<TimelineElement>,
    interval_from_previous: Option<PositiveTimeDelta>,
    cached_duration: PositiveTimeDelta,
    cached_start_time: DateTime<Utc>,
}

impl TrainPath {
    pub(crate) fn id(&self) -> &TrainPathId {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }

    pub(crate) fn timeline_elements(&self) -> Iter<'_, TimelineElement> {
        self.timeline_elements.nonempty_iter()
    }

    pub(crate) fn cached_duration(&self) -> PositiveTimeDelta {
        self.cached_duration
    }
    pub(crate) fn cached_start_time(&self) -> DateTime<Utc> {
        self.cached_start_time
    }
}

impl From<CheckedTrainPathMapping> for TrainPath {
    fn from(checked_train_path: CheckedTrainPathMapping) -> Self {
        Self {
            id: checked_train_path.id,
            name: checked_train_path.name,
            train_type: checked_train_path.train_type,
            timeline_elements: checked_train_path
                .timeline_elements
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            interval_from_previous: checked_train_path.interval_from_previous,
            cached_duration: checked_train_path.cached_duration,
            cached_start_time: checked_train_path.cached_start_time,
        }
    }
}
impl From<TrainPath> for TrainPathMapping {
    fn from(train_path: TrainPath) -> Self {
        Self {
            id: train_path.id,
            name: train_path.name,
            train_type: train_path.train_type,
            timeline_elements: train_path
                .timeline_elements
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            interval_from_previous: train_path.interval_from_previous.map(|d| d.as_time_delta()),
            cached_duration: train_path.cached_duration.as_time_delta(),
            cached_start_time: train_path.cached_start_time,
        }
    }
}

impl From<TrainPath> for TrainPathView {
    fn from(train_path: TrainPath) -> Self {
        Self {
            id: train_path.id,
            name: train_path.name,
            train_type: train_path.train_type,
            timeline_elements: train_path
                .timeline_elements
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            interval_from_previous: train_path.interval_from_previous.map(|d| d.as_time_delta()),
            cached_duration: train_path.cached_duration.as_time_delta(),
            cached_start_time: train_path.cached_start_time,
        }
    }
}

impl TryFrom<TrainPathMapping> for TrainPath {
    type Error = crate::models::error::CoreRestoreError;

    fn try_from(train_path: TrainPathMapping) -> Result<Self, Self::Error> {
        let timeline_elements = {
            let elems = train_path
                .timeline_elements
                .into_iter()
                .map(TryInto::try_into)
                .collect::<Result<Vec<_>, _>>()?;

            NEVec::try_from_vec(elems).ok_or(CoreRestoreError::EmptyTrainPath)?
        };
        let interval_from_previous = train_path
            .interval_from_previous
            .and_then(PositiveTimeDelta::new); // This is optional, so if it's not positive, we just treat it as None.

        let cached_duration = PositiveTimeDelta::new(train_path.cached_duration).ok_or(
            CoreRestoreError::NotPositiveTimeDelta {
                details: "Cached duration in train path must be positive".into(),
            },
        )?;

        Ok(Self {
            id: train_path.id,
            name: train_path.name,
            train_type: train_path.train_type,
            timeline_elements,
            interval_from_previous,
            cached_duration,
            cached_start_time: train_path.cached_start_time,
        })
    }
}

#[cfg(test)]
mod tests {

    use chrono::{TimeDelta, TimeZone};

    use super::*;

    fn base_time() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap()
    }

    #[test]
    fn restore_fails_on_empty_train_path() {
        // given
        let schedule_mapping = TrainPathMapping {
            id: TrainPathId::new_v4(),
            name: "Test Train Path".to_string(),
            train_type: todorailway_types::TrainType::Local,
            timeline_elements: vec![], // empty timeline elements
            interval_from_previous: None,
            cached_duration: TimeDelta::seconds(0),
            cached_start_time: base_time(),
        };

        // when
        let train_path: Result<TrainPath, _> = schedule_mapping.try_into();

        // then
        assert!(matches!(train_path, Err(CoreRestoreError::EmptyTrainPath)));
    }
}
