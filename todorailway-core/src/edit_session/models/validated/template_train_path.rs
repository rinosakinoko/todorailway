use chrono::TimeDelta;
use nonempty::NonEmpty;
use todorailway_types::{TemplateTrainPathId, TrainType};

use crate::edit_session::{
    models::validated::time::PositiveTimeDelta, DraftTemplateTimelineElement,
    DraftTemplateTrainPath, TemplateTrainPathValidationError,
};
use domain_rules::inspect_template_train_path_fields;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateTrainPath {
    id: TemplateTrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NonEmpty<ValidatedTemplateTimelineElement>,
    cached_duration: PositiveTimeDelta, // 導出済み不変キャッシュ validatedは不変なので初期化時にtimeline_elementsから計算してキャッシュしておく。毎回計算するのは無駄かつResut処理が大変なので
}
impl ValidatedTemplateTrainPath {
    pub(crate) fn from_draft(
        draft: &DraftTemplateTrainPath,
    ) -> Result<Self, TemplateTrainPathValidationError> {
        let id = draft
            .train_path_id()
            .unwrap_or(TemplateTrainPathId::new_v4());

        let (name, train_type, timeline_elements, duration) =
            match inspect_template_train_path_fields(draft) {
                Ok((name, train_type, timeline_elements, duration)) => {
                    (name, train_type, timeline_elements, duration)
                }
                Err(errs) => {
                    return Err(errs.head);
                }
            };

        Ok(Self {
            id,
            name,
            train_type,
            timeline_elements,
            cached_duration: duration,
        })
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

    pub(crate) fn duration(&self) -> PositiveTimeDelta {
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
    duration: PositiveTimeDelta,
}
impl ValidatedTemplateSegment {
    pub(crate) fn new(name: String, note: Option<String>, duration: PositiveTimeDelta) -> Self {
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
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateBuffer {
    name: Option<String>,
    duration: PositiveTimeDelta,
}
impl ValidatedTemplateBuffer {
    pub(crate) fn new(name: Option<String>, duration: PositiveTimeDelta) -> Self {
        Self { name, duration }
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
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
    let result = inspect_template_train_path_fields(draft);
    match result {
        Ok(_) => vec![],
        Err(errs) => errs
            .into_iter()
            .map(DraftTemplateTrainPathWarning::from)
            .collect(),
    }
}

mod domain_rules {

    use super::*;
    pub(super) fn inspect_template_train_path_fields(
        draft: &DraftTemplateTrainPath,
    ) -> Result<
        (
            String,
            TrainType,
            NonEmpty<ValidatedTemplateTimelineElement>,
            PositiveTimeDelta,
        ),
        NonEmpty<TemplateTrainPathValidationError>,
    > {
        let (name, train_type, tl_elem_cloned, tl_elem) = (
            draft.name().map(|s| s.to_string()),
            draft.train_type().cloned(),
            draft.timeline_elements().cloned(),
            draft.timeline_elements(),
        );

        let timeline_elements_is_nonempty_and_valid =
            validate_timeline_elements(tl_elem_cloned).and_then(non_empty_timeline_elements);
        let train_path_duration_is_valid = train_path_duration_is_invalid(tl_elem);

        match (
            name_exists(name),
            train_type_exists(train_type),
            timeline_elements_is_nonempty_and_valid,
            train_path_duration_is_valid,
        ) {
            (Ok(name), Ok(train_type), Ok(timeline_elements), Ok(duration)) => {
                Ok((name, train_type, timeline_elements, duration))
            }
            (name_res, train_type_res, timeline_elements_res, train_path_duration_res) => {
                let mut errs = Vec::new();
                if let Err(e) = name_res {
                    errs.push(e);
                }
                if let Err(e) = train_type_res {
                    errs.push(e);
                }
                if let Err(e) = timeline_elements_res {
                    errs.push(e);
                }
                if let Err(e) = train_path_duration_res {
                    errs.push(e);
                }
                let errs = NonEmpty::from_vec(errs).unwrap(); // ここは絶対に空にならないので unwrap してよい
                Err(errs)
            }
        }
    }
    fn name_exists(name: Option<String>) -> Result<String, TemplateTrainPathValidationError> {
        name.ok_or(TemplateTrainPathValidationError::NotNamed)
    }

    fn train_type_exists(
        train_type: Option<TrainType>,
    ) -> Result<TrainType, TemplateTrainPathValidationError> {
        train_type.ok_or(TemplateTrainPathValidationError::WithoutTrainType)
    }

    fn validate_timeline_elements(
        timeline_elements: impl Iterator<Item = DraftTemplateTimelineElement>,
    ) -> Result<Vec<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        let mut validated_elements = Vec::new();
        for (index, elem) in timeline_elements.enumerate() {
            match elem.segment().name() {
                Some(name) => {
                    let validated_segment = ValidatedTemplateSegment::new(
                        name.to_string(),
                        elem.segment().note().map(|n| n.to_string()),
                        PositiveTimeDelta::new(elem.segment().duration()).map_err(|e| {
                            TemplateTrainPathValidationError::TimelineElementDurationNotPositive(e)
                        })?,
                    );
                    let validated_buffer = ValidatedTemplateBuffer::new(
                        elem.buffer().name().map(|n| n.to_string()),
                        PositiveTimeDelta::new(elem.buffer().duration()).map_err(|e| {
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

    fn non_empty_timeline_elements(
        timeline_elements: Vec<ValidatedTemplateTimelineElement>,
    ) -> Result<NonEmpty<ValidatedTemplateTimelineElement>, TemplateTrainPathValidationError> {
        match NonEmpty::from_vec(timeline_elements) {
            Some(non_empty_timeline_elements) => Ok(non_empty_timeline_elements),
            None => Err(TemplateTrainPathValidationError::EmptyTrainPath),
        }
    }

    fn train_path_duration_is_invalid<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTemplateTimelineElement>,
    ) -> Result<PositiveTimeDelta, TemplateTrainPathValidationError> {
        let total_duration = timeline_elements
            .map(|elem| elem.segment().duration() + elem.buffer().duration())
            .sum::<TimeDelta>();

        PositiveTimeDelta::new(total_duration)
            .map_err(|e| TemplateTrainPathValidationError::InvalidTotalDuration(e))
    }
}
