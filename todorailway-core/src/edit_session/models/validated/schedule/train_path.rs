use chrono::TimeDelta;
use nonempty::NonEmpty;
use todorailway_types::{TrainPathId, TrainType};

use crate::edit_session::{
    models::validated::{
        error::TrainPathValidationError, time::PositiveTimeDelta,
        train_path::timeline_element::ValidatedTimelineElement,
    },
    DraftTrainPath,
};

mod timeline_element;

#[derive(Debug, Clone)]
pub struct ValidatedTrainPath {
    id: TrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NonEmpty<ValidatedTimelineElement>,
    start_time_delta_from_before: Option<PositiveTimeDelta>,
}
impl ValidatedTrainPath {
    pub fn try_new(
        id: TrainPathId,
        name: String,
        train_type: TrainType,
        timeline_elements: Vec<ValidatedTimelineElement>,
        start_time_delta_from_before: Option<PositiveTimeDelta>,
    ) -> Result<Self, TrainPathValidationError> {
        let timeline_elements = NonEmpty::from_vec(timeline_elements)
            .ok_or(TrainPathValidationError::EmptyTrainPath)?;

        Ok(Self {
            id,
            name,
            train_type,
            timeline_elements,
            start_time_delta_from_before,
        })
    }
    pub(crate) fn from_draft(draft: &DraftTrainPath) -> Self {
        let timeline_elements = draft
            .timeline_elements()
            .map(ValidatedTimelineElement::from_draft)
            .collect();

        Self {
            id: draft
                .train_path_id()
                .clone()
                .unwrap_or(TrainPathId::new_v4()),
            name: draft.name().cloned().unwrap_or_default(),
            train_type: draft.train_type().cloned().unwrap_or_default(),
            timeline_elements,
            start_time_delta_from_before: None,
        }
    }

    pub(crate) fn id(&self) -> &TrainPathId {
        &self.id
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }

    pub(crate) fn timeline_elements(&self) -> impl Iterator<Item = &ValidatedTimelineElement> {
        self.timeline_elements.iter()
    }

    pub(crate) fn start_time_delta_from_before(&self) -> TimeDelta {
        match self.start_time_delta_from_before {
            Some(delta) => delta.as_time_delta(),
            None => TimeDelta::zero(),
        }
    }
}
#[cfg(test)]
mod validation_tests;

#[cfg(test)]
mod search_tests;
