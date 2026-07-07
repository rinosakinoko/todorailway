use nonempty_collections::{vector::Iter, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::{TrainPathId, TrainType};

use crate::models::{
    checked_mapping::CheckedTrainPathMapping,
    domain::{time::PositiveTimeDelta, timeline_element::TimelineElement},
};

#[derive(Debug, Clone)]
pub(crate) struct TrainPath {
    id: TrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NEVec<TimelineElement>,
    interval_from_previous: Option<PositiveTimeDelta>,
    cached_duration: PositiveTimeDelta,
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
        }
    }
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

    pub(crate) fn interval_from_previous(&self) -> Option<PositiveTimeDelta> {
        self.interval_from_previous
    }
    pub(crate) fn cached_duration(&self) -> PositiveTimeDelta {
        self.cached_duration
    }
}
