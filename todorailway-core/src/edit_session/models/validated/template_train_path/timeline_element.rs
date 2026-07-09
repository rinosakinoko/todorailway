use validated::Validated;

use super::super::rules::timeline_element::template as rules;
use crate::edit_session::{
    models::validated::{error::TemplateTimelineElementValidationError, time::ValidatedTimeDelta},
    CheckedTemplateTimelineElementMapping, DraftTemplateTimelineElement, TemplateTimelineElement,
};
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ValidatedTemplateTimelineElement {
    name: String,
    note: Option<String>,
    segment: ValidatedTimeDelta,
    buffer: ValidatedTimeDelta,
}
impl ValidatedTemplateTimelineElement {
    pub(crate) fn from_draft(
        draft: &DraftTemplateTimelineElement,
    ) -> Validated<Self, TemplateTimelineElementValidationError> {
        let name = Validated::from(rules::name_exists(draft.name().map(Into::into)));
        let segment = Validated::from(rules::segment_duration_is_valid(draft.segment()));
        let buffer = Validated::from(rules::buffer_duration_is_valid(draft.buffer()));
        Validated::map3(name, segment, buffer, |name, segment, buffer| Self {
            name,
            note: draft.note().map(|n| n.to_string()),
            segment,
            buffer,
        })
    }
}
impl From<ValidatedTemplateTimelineElement> for CheckedTemplateTimelineElementMapping {
    fn from(validated: ValidatedTemplateTimelineElement) -> Self {
        Self {
            name: validated.name,
            note: validated.note,
            segment: validated.segment.into(),
            buffer: validated.buffer.into(),
        }
    }
}

impl From<ValidatedTemplateTimelineElement> for TemplateTimelineElement {
    fn from(validated: ValidatedTemplateTimelineElement) -> Self {
        let map = CheckedTemplateTimelineElementMapping::from(validated);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTemplateTimelineElementWarning {
    NotNamed,
    InvalidSegmentDuration,
    InvalidBufferDuration,
}
impl From<TemplateTimelineElementValidationError> for DraftTemplateTimelineElementWarning {
    fn from(err: TemplateTimelineElementValidationError) -> Self {
        match err {
            TemplateTimelineElementValidationError::NotNamed => Self::NotNamed,
            TemplateTimelineElementValidationError::InvalidSegmentDuration(_) => {
                Self::InvalidSegmentDuration
            }
            TemplateTimelineElementValidationError::InvalidBufferDuration(_) => {
                Self::InvalidBufferDuration
            }
        }
    }
}
