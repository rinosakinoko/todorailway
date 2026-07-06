use chrono::TimeDelta;
use nonempty_collections::NEVec;
use todorailway_types::{TrainPathId, TrainType};
use validated::Validated;

use crate::edit_session::{
    models::validated::{
        error::TrainPathValidationError,
        schedule::timeline_element::{DraftTimelineElementWarning, ValidatedTimelineElement},
        time::ValidatedTimeDelta,
    },
    DraftTrainPath,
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
        let name = Validated::from(domain_rules::name_exists(draft.name().map(Into::into)));
        let train_type =
            Validated::from(domain_rules::train_type_exists(draft.train_type().cloned()));
        let timeline_elements =
            domain_rules::validate_timeline_elements(draft.timeline_elements().cloned());
        let duration = Validated::from(domain_rules::train_path_duration_is_invalid(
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

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    EmptyTrainPath,
    TimelineElement {
        index: usize,
        detail: DraftTimelineElementWarning,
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
                detail: source.into(),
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

mod domain_rules {

    use chrono::TimeDelta;
    use nonempty_collections::{nev, IntoNonEmptyIterator, NEVec, NonEmptyIterator};
    use todorailway_types::TrainType;
    use validated::Validated;

    use crate::edit_session::{
        models::validated::{
            error::TrainPathValidationError, schedule::timeline_element::ValidatedTimelineElement,
            time::ValidatedTimeDelta, utils::transpose_validated_nevec,
        },
        DraftTimelineElement,
    };

    pub(super) fn name_exists(name: Option<String>) -> Result<String, TrainPathValidationError> {
        name.ok_or(TrainPathValidationError::NotNamed)
    }

    pub(super) fn train_type_exists(
        train_type: Option<TrainType>,
    ) -> Result<TrainType, TrainPathValidationError> {
        train_type.ok_or(TrainPathValidationError::WithoutTrainType)
    }

    pub(super) fn validate_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTimelineElement>,
    ) -> Validated<NEVec<ValidatedTimelineElement>, TrainPathValidationError> {
        let nonempty = match non_empty_timeline_elements(timeline_elements) {
            Ok(n) => n,
            Err(e) => return Validated::Fail(nev![e]),
        };

        parse_timeline_elements(nonempty)
    }

    fn non_empty_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTimelineElement>,
    ) -> Result<NEVec<DraftTimelineElement>, TrainPathValidationError> {
        match NEVec::try_from_vec(timeline_elements.collect()) {
            Some(non_empty) => Ok(non_empty),
            None => Err(TrainPathValidationError::EmptyTrainPath),
        }
    }

    fn parse_timeline_elements(
        timeline_elements: NEVec<DraftTimelineElement>,
    ) -> Validated<NEVec<ValidatedTimelineElement>, TrainPathValidationError> {
        let validate_result: NEVec<Validated<_, _>> = timeline_elements
            .into_nonempty_iter()
            .enumerate()
            .map(|(i, elem)| {
                ValidatedTimelineElement::from_draft(&elem).map_err(|errs| {
                    // Validated<T,E>のEがNEVec<E>なので、index付きのエラーに変換する
                    errs.into_nonempty_iter()
                        .map(|e| TrainPathValidationError::TimelineElement {
                            index: i,
                            source: e,
                        })
                        .collect()
                })
            })
            .collect();

        transpose_validated_nevec(validate_result)
    }

    pub(super) fn train_path_duration_is_invalid<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTimelineElement>,
    ) -> Result<ValidatedTimeDelta, TrainPathValidationError> {
        let total_duration = timeline_elements
            .map(|elem| elem.segment().duration() + elem.buffer().duration())
            .sum::<TimeDelta>();

        ValidatedTimeDelta::new(total_duration)
            .map_err(TrainPathValidationError::InvalidTotalDuration)
    }
}
