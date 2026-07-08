use nonempty_collections::{IntoNonEmptyIterator, NEVec, NonEmptyIterator};
use todorailway_types::{TemplateTrainPathId, TrainType};
use validated::Validated::{self, Fail, Good};

use crate::edit_session::{
    models::validated::time::ValidatedTimeDelta, CheckedTemplateTrainPathMapping,
    DraftTemplateTrainPath, FromMEReult, TemplateTrainPath, TemplateTrainPathValidationError,
};

use super::rules::train_path::template as rules;
mod timeline_element;
pub use timeline_element::DraftTemplateTimelineElementWarning;
pub(crate) use timeline_element::{
    ValidatedTemplateBuffer, ValidatedTemplateSegment, ValidatedTemplateTimelineElement,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ValidatedTemplateTrainPath {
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
impl From<ValidatedTemplateTrainPath> for CheckedTemplateTrainPathMapping {
    fn from(validated: ValidatedTemplateTrainPath) -> Self {
        Self {
            id: validated.id,
            name: validated.name,
            train_type: validated.train_type,
            timeline_elements: validated
                .timeline_elements
                .into_nonempty_iter()
                .map(|mapping| mapping.into())
                .collect(),
            cached_duration: validated.cached_duration.into(),
        }
    }
}
impl From<ValidatedTemplateTrainPath> for TemplateTrainPath {
    fn from(validated: ValidatedTemplateTrainPath) -> Self {
        let map = CheckedTemplateTrainPathMapping::from(validated);
        map.into()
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
        details: NEVec<DraftTemplateTimelineElementWarning>,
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
                    details: source
                        .into_nevec()
                        .into_nonempty_iter()
                        .map(Into::into)
                        .collect(),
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

#[cfg(test)]
mod _test_train_path;

#[cfg(test)]
mod _test_timeline_element;
