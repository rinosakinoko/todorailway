use chrono::{DateTime, Utc};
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
    cached_start_time: DateTime<Utc>,
}
impl ValidatedTrainPath {
    pub(crate) fn from_draft(
        draft: &DraftTrainPath,
        interval_from_previous: Option<ValidatedTimeDelta>,
        cached_start_time: DateTime<Utc>,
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
                cached_start_time,
            },
        )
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
            cached_start_time: value.cached_start_time,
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
