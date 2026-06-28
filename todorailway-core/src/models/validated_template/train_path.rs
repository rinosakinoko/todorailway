use chrono::Duration;
use nonempty::NonEmpty;
use todorailway_types::{TemplateTrainPathId, TrainType};

use crate::{
    edit_session::{DraftTemplateTimelineElement, DraftTemplateTrainPath},
    models::TemplateTrainPathValidationError,
};

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ValidatedTemplateTrainPath {
    id: TemplateTrainPathId,
    name: String,
    train_type: TrainType,
    timeline_elements: NonEmpty<ValidatedTemplateTimelineElement>,
}
impl ValidatedTemplateTrainPath {
    pub(crate) fn from_draft(
        draft: &DraftTemplateTrainPath,
    ) -> Result<Self, TemplateTrainPathValidationError> {
        let id = draft
            .train_path_id()
            .unwrap_or(TemplateTrainPathId::new_v4());
        let name = draft
            .name()
            .ok_or(TemplateTrainPathValidationError::NotNamed)?
            .clone();
        let train_type = draft
            .train_type()
            .ok_or(TemplateTrainPathValidationError::WithoutTrainType)?
            .clone();

        let is_duration_less_than_or_equal_to_24_hours = draft
            .timeline_elements()
            .map(|elem| elem.segment().duration() + elem.buffer().duration())
            .sum::<Duration>()
            <= Duration::hours(24);

        if !is_duration_less_than_or_equal_to_24_hours {
            return Err(TemplateTrainPathValidationError::TooLongTrainPath);
        }

        let timeline_elements = NonEmpty::from_vec(
            draft
                .timeline_elements()
                .enumerate()
                .map(|(index, elem)| ValidatedTemplateTimelineElement::from_draft(elem, index))
                .collect::<Result<Vec<_>, _>>()?,
        )
        .ok_or(TemplateTrainPathValidationError::EmptyTrainPath)?;

        Ok(Self {
            id,
            name,
            train_type,
            timeline_elements,
        })
    }

    pub(crate) fn id(&self) -> TemplateTrainPathId {
        self.id
    }

    pub(crate) fn name(&self) -> &String {
        &self.name
    }

    pub(crate) fn train_type(&self) -> &TrainType {
        &self.train_type
    }

    pub(crate) fn duration(&self) -> Duration {
        self.timeline_elements
            .iter()
            .map(|elem| elem.0.duration + elem.1.duration)
            .sum()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct ValidatedTemplateTimelineElement(ValidatedTemplateSegment, ValidatedTemplateBuffer);
impl ValidatedTemplateTimelineElement {
    fn from_draft(
        draft: &DraftTemplateTimelineElement,
        index: usize,
    ) -> Result<Self, TemplateTrainPathValidationError> {
        let segment_name = draft
            .segment()
            .name()
            .cloned()
            .ok_or(TemplateTrainPathValidationError::NotNamedSegment { index })?;

        let segment_note = draft.segment().note().cloned();
        let segment_duration = draft.segment().duration();
        let buffer_name = draft.buffer().name().cloned();
        let buffer_duration = draft.buffer().duration();

        Ok(Self(
            ValidatedTemplateSegment {
                name: segment_name,
                note: segment_note,
                duration: segment_duration,
            },
            ValidatedTemplateBuffer {
                name: buffer_name,
                duration: buffer_duration,
            },
        ))
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct ValidatedTemplateSegment {
    name: String,
    note: Option<String>,
    duration: Duration,
}

#[derive(Debug, Clone, Eq, PartialEq)]
struct ValidatedTemplateBuffer {
    name: Option<String>,
    duration: Duration,
}
