use chrono::TimeDelta;

use nonempty_collections::NEVec;
use todorailway_types::{TemplateTrainPathId, TrainType};
use validated::Validated::{self, Fail, Good};

use crate::edit_session::{
    models::validated::{template_train_path::domain_rules::name_exists, time::ValidatedTimeDelta},
    DraftTemplateTimelineElement, DraftTemplateTrainPath, TemplateTrainPathValidationError,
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
        let name = Validated::from(name_exists(draft.name().map(Into::into)));
        let train_type =
            Validated::from(domain_rules::train_type_exists(draft.train_type().cloned()));
        let timeline_elements = Validated::from(
            domain_rules::validate_timeline_elements(draft.timeline_elements().cloned())
                .and_then(domain_rules::non_empty_timeline_elements),
        );
        let duration = Validated::from(domain_rules::train_path_duration_is_invalid(
            draft.timeline_elements(),
        ));

        Validated::map4(
            name,
            train_type,
            timeline_elements,
            duration,
            |name, train_type, timeline_elements, duration| Self {
                id: draft
                    .train_path_id()
                    .unwrap_or(TemplateTrainPathId::new_v4()),
                name,
                train_type,
                timeline_elements,
                cached_duration: duration,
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
pub struct ValidatedTemplateTimelineElement(ValidatedTemplateSegment, ValidatedTemplateBuffer);
impl ValidatedTemplateTimelineElement {
    pub(crate) fn new(segment: ValidatedTemplateSegment, buffer: ValidatedTemplateBuffer) -> Self {
        Self(segment, buffer)
    }

    pub(crate) fn segment(&self) -> &ValidatedTemplateSegment {
        &self.0
    }

    pub(crate) fn buffer(&self) -> &ValidatedTemplateBuffer {
        &self.1
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateSegment {
    name: String,
    note: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedTemplateSegment {
    pub(crate) fn new(name: String, note: Option<String>, duration: ValidatedTimeDelta) -> Self {
        Self {
            name,
            note,
            duration,
        }
    }
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
    pub(crate) fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }
    pub(crate) fn duration(&self) -> ValidatedTimeDelta {
        self.duration
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateBuffer {
    name: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedTemplateBuffer {
    pub(crate) fn new(name: Option<String>, duration: ValidatedTimeDelta) -> Self {
        Self { name, duration }
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn duration(&self) -> ValidatedTimeDelta {
        self.duration
    }
}
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTemplateTrainPathWarning {
    NotNamed,
    WithoutTrainType,
    NotNamedSegment { index: usize },
    EmptyTrainPath,
    InvalidTotalDuration,
    TimelineDurationNotPositive,
}

impl From<TemplateTrainPathValidationError> for DraftTemplateTrainPathWarning {
    fn from(err: TemplateTrainPathValidationError) -> Self {
        match err {
            TemplateTrainPathValidationError::NotNamed => Self::NotNamed,
            TemplateTrainPathValidationError::WithoutTrainType => Self::WithoutTrainType,
            TemplateTrainPathValidationError::NotNamedSegment { index } => {
                Self::NotNamedSegment { index }
            }
            TemplateTrainPathValidationError::EmptyTrainPath => Self::EmptyTrainPath,
            TemplateTrainPathValidationError::InvalidTotalDuration(_) => Self::InvalidTotalDuration,
            TemplateTrainPathValidationError::TimelineElementDurationNotPositive(_) => {
                Self::TimelineDurationNotPositive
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
    ) -> Result<Vec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let mut validated_elements = Vec::new();
        for (index, elem) in timeline_elements.enumerate() {
            match elem.segment().name() {
                Some(name) => {
                    let validated_segment = ValidatedTemplateSegment::new(
                        name.to_string(),
                        elem.segment().note().map(|n| n.to_string()),
                        ValidatedTimeDelta::new(elem.segment().duration()).map_err(|e| {
                            TemplateTrainPathValidationError::TimelineElementDurationNotPositive(e)
                        })?,
                    );
                    let validated_buffer = ValidatedTemplateBuffer::new(
                        elem.buffer().name().map(|n| n.to_string()),
                        ValidatedTimeDelta::new(elem.buffer().duration()).map_err(|e| {
                            TemplateTrainPathValidationError::TimelineElementDurationNotPositive(e)
                        })?,
                    );
                    validated_elements.push(ValidatedTemplateTimelineElement::new(
                        validated_segment,
                        validated_buffer,
                    ));
                }
                None => {
                    return Err(TemplateTrainPathValidationError::NotNamedSegment { index });
                }
            }
        }
        Ok(validated_elements)
    }

    pub(super) fn non_empty_timeline_elements(
        timeline_elements: Vec<ValidatedTemplateTimelineElement>,
    ) -> Result<NEVec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        match NEVec::try_from_vec(timeline_elements) {
            Some(non_empty_timeline_elements) => Ok(non_empty_timeline_elements),
            None => Err(TemplateTrainPathValidationError::EmptyTrainPath),
        }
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
