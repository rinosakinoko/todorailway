use chrono::TimeDelta;
use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::{TrainPathId, TrainType};
use validated::Validated;

use super::super::rules::train_path::domain as rules;
use crate::{
    edit_session::{
        models::validated::{
            error::{FromMEReult, TrainPathValidationError},
            schedule::timeline_element::{DraftTimelineElementWarning, ValidatedTimelineElement},
            time::ValidatedTimeDelta,
        },
        DraftTrainPath,
    },
    models::{checked_mapping::CheckedTrainPathMapping, TrainPath},
};
#[derive(Debug, Clone)]
pub struct ValidatedTrainPath {
    id: TrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NEVec<ValidatedTimelineElement>,
    // 前のTrainPathとの間隔。なければNone
    interval_from_previous: Option<ValidatedTimeDelta>,
    cached_duration: ValidatedTimeDelta,
}
impl ValidatedTrainPath {
    pub(crate) fn from_draft(
        draft: &DraftTrainPath,
        interval_from_previous: Option<ValidatedTimeDelta>,
    ) -> Validated<Self, TrainPathValidationError> {
        let name = Validated::from(rules::name_exists(draft.name().map(Into::into)));
        let train_type = Validated::from(rules::train_type_exists(draft.train_type().cloned()));
        let timeline_elements =
            Validated::from_meresult(rules::parse_timeline_elements(draft.timeline_elements()));
        let duration = Validated::from(rules::train_path_duration_is_invalid(
            draft.timeline_elements(),
        ));

        Validated::map4(
            name,
            train_type,
            timeline_elements,
            duration,
            |name, train_type, timeline_elements, cached_duration| Self {
                id: draft.train_path_id(),
                name,
                train_type,
                timeline_elements,
                interval_from_previous,
                cached_duration,
            },
        )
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

    pub(crate) fn interval_from_previous(&self) -> TimeDelta {
        match self.interval_from_previous {
            Some(delta) => delta.as_time_delta(),
            None => TimeDelta::zero(),
        }
    }
    pub(crate) fn duration(&self) -> ValidatedTimeDelta {
        self.cached_duration
    }
}

impl From<ValidatedTrainPath> for CheckedTrainPathMapping {
    fn from(value: ValidatedTrainPath) -> Self {
        Self {
            id: value.id,
            name: value.name,
            train_type: value.train_type,
            timeline_elements: value
                .timeline_elements
                .into_nonempty_iter()
                .map(Into::into)
                .collect(),
            interval_from_previous: value.interval_from_previous.map(Into::into),
            cached_duration: value.cached_duration.into(),
        }
    }
}
impl From<ValidatedTrainPath> for TrainPath {
    fn from(value: ValidatedTrainPath) -> Self {
        let mapping: CheckedTrainPathMapping = value.into();
        mapping.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    EmptyTrainPath,
    TimelineElement {
        index: usize,
        detail: NEVec<DraftTimelineElementWarning>,
    },
    InvalidTotalDuration,
}

impl From<TrainPathValidationError> for DraftTrainPathWarning {
    fn from(err: TrainPathValidationError) -> Self {
        match err {
            TrainPathValidationError::NotNamed => Self::NotNamed,
            TrainPathValidationError::WithoutTrainType => Self::WithoutTrainType,
            TrainPathValidationError::EmptyTrainPath => Self::EmptyTrainPath,
            TrainPathValidationError::TimelineElement { index, source } => Self::TimelineElement {
                index,
                detail: source
                    .into_nevec()
                    .into_nonempty_iter()
                    .map(Into::into)
                    .collect(),
            },
            TrainPathValidationError::InvalidTotalDuration(_) => Self::InvalidTotalDuration,
        }
    }
}

pub(crate) fn warnings_for_train_path(
    draft: &DraftTrainPath,
    delta: Option<ValidatedTimeDelta>,
) -> Vec<DraftTrainPathWarning> {
    let result = ValidatedTrainPath::from_draft(draft, delta);
    match result {
        Validated::Good(_) => Vec::new(),
        Validated::Fail(errors) => errors
            .into_iter()
            .map(DraftTrainPathWarning::from)
            .collect(),
    }
}
