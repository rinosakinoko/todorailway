use chrono::TimeDelta;

use nonempty_collections::NEVec;
use todorailway_types::{TemplateTrainPathId, TrainType};
use validated::Validated::{self, Fail, Good};

use crate::edit_session::{
    models::validated::time::ValidatedTimeDelta, DraftTemplateTimelineElement,
    DraftTemplateTrainPath, TemplateTrainPathValidationError,
};
mod timeline_element;
pub use timeline_element::{
    DraftTemplateTimelineElementWarning, ValidatedTemplateBuffer, ValidatedTemplateSegment,
    ValidatedTemplateTimelineElement,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateTrainPath {
    id: TemplateTrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NEVec<ValidatedTemplateTimelineElement>,
    cached_duration: ValidatedTimeDelta, // 導出済み不変キャッシュ validatedは不変なので初期化時にtimeline_elementsから計算してキャッシュしておく。毎回計算するのは無駄かつResut処理が大変なので
}
impl ValidatedTemplateTrainPath {
    pub(crate) fn from_draft(
        draft: &DraftTemplateTrainPath,
    ) -> Validated<Self, TemplateTrainPathValidationError> {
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
                cached_duration,
            },
        )
    }

    pub(crate) fn id(&self) -> TemplateTrainPathId {
        self.id
    }

    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }

    pub(crate) fn duration(&self) -> ValidatedTimeDelta {
        self.cached_duration
    }

    pub(crate) fn timeline_elements(
        &self,
    ) -> impl Iterator<Item = &ValidatedTemplateTimelineElement> {
        self.timeline_elements.iter()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTemplateTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    EmptyTrainPath,
    InvalidTotalDuration,
    TimelineElement {
        index: usize,
        details: DraftTemplateTimelineElementWarning,
    },
}

impl From<TemplateTrainPathValidationError> for DraftTemplateTrainPathWarning {
    fn from(err: TemplateTrainPathValidationError) -> Self {
        match err {
            TemplateTrainPathValidationError::NotNamed => Self::NotNamed,
            TemplateTrainPathValidationError::WithoutTrainType => Self::WithoutTrainType,
            TemplateTrainPathValidationError::EmptyTrainPath => Self::EmptyTrainPath,
            TemplateTrainPathValidationError::InvalidTotalDuration(_) => Self::InvalidTotalDuration,
            TemplateTrainPathValidationError::TimelineElement { index, source } => {
                Self::TimelineElement {
                    index,
                    details: source.into(),
                }
            }
        }
    }
}

pub(crate) fn warnings_for_template_train_path(
    draft: &DraftTemplateTrainPath,
) -> Vec<DraftTemplateTrainPathWarning> {
    let result = ValidatedTemplateTrainPath::from_draft(draft);
    match result {
        Good(_) => Vec::new(),
        Fail(errors) => errors
            .into_iter()
            .map(DraftTemplateTrainPathWarning::from)
            .collect(),
    }
}

mod domain_rules {

    use nonempty_collections::{nev, IntoNonEmptyIterator, NonEmptyIterator};

    use crate::edit_session::models::validated::{
        template_train_path::timeline_element::ValidatedTemplateTimelineElement,
        utils::transpose_validated_nevec,
    };

    use super::*;

    pub(super) fn name_exists(
        name: Option<String>,
    ) -> Result<String, TemplateTrainPathValidationError> {
        name.ok_or(TemplateTrainPathValidationError::NotNamed)
    }

    pub(super) fn train_type_exists(
        train_type: Option<TrainType>,
    ) -> Result<TrainType, TemplateTrainPathValidationError> {
        train_type.ok_or(TemplateTrainPathValidationError::WithoutTrainType)
    }

    pub(super) fn validate_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTemplateTimelineElement>,
    ) -> Validated<NEVec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let nonempty = match non_empty_timeline_elements(timeline_elements) {
            Ok(n) => n,
            Err(e) => return Validated::Fail(nev![e]),
        };

        parse_timeline_elements(nonempty)
    }

    fn non_empty_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTemplateTimelineElement>,
    ) -> Result<NEVec<DraftTemplateTimelineElement>, TemplateTrainPathValidationError> {
        match NEVec::try_from_vec(timeline_elements.collect()) {
            Some(non_empty) => Ok(non_empty),
            None => Err(TemplateTrainPathValidationError::EmptyTrainPath),
        }
    }

    fn parse_timeline_elements(
        timeline_elements: NEVec<DraftTemplateTimelineElement>,
    ) -> Validated<NEVec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let validate_result: NEVec<Validated<_, _>> = timeline_elements
            .into_nonempty_iter()
            .enumerate()
            .map(|(i, elem)| {
                ValidatedTemplateTimelineElement::from_draft(&elem).map_err(|errs| {
                    // Validated<T,E>のEがNEVec<E>なので、index付きのエラーに変換する
                    errs.into_nonempty_iter()
                        .map(|e| TemplateTrainPathValidationError::TimelineElement {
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
        timeline_elements: impl Iterator<Item = &'a DraftTemplateTimelineElement>,
    ) -> Result<ValidatedTimeDelta, TemplateTrainPathValidationError> {
        let total_duration = timeline_elements
            .map(|elem| elem.segment().duration() + elem.buffer().duration())
            .sum::<TimeDelta>();

        ValidatedTimeDelta::new(total_duration)
            .map_err(TemplateTrainPathValidationError::InvalidTotalDuration)
    }
}

#[cfg(test)]
mod _test_train_path;

#[cfg(test)]
mod _test_timeline_element;
