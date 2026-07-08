use validated::Validated;

use super::super::rules::timeline_element::template as rules;
use crate::edit_session::{
    models::validated::{error::TemplateTimelineElementValidationError, time::ValidatedTimeDelta},
    CheckedTemplateBufferMapping, CheckedTemplateSegmentMapping,
    CheckedTemplateTimelineElementMapping, DraftTemplateBuffer, DraftTemplateSegment,
    DraftTemplateTimelineElement, TemplateBuffer, TemplateSegment, TemplateTimelineElement,
};
#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ValidatedTemplateTimelineElement(
    ValidatedTemplateSegment,
    ValidatedTemplateBuffer,
);
impl ValidatedTemplateTimelineElement {
    pub(crate) fn from_draft(
        draft: &DraftTemplateTimelineElement,
    ) -> Validated<Self, TemplateTimelineElementValidationError> {
        let seg = ValidatedTemplateSegment::from_draft(draft.segment());
        let buf = ValidatedTemplateBuffer::from_draft(draft.buffer());
        Validated::map2(seg, buf, Self)
    }

    pub(crate) fn segment(&self) -> &ValidatedTemplateSegment {
        &self.0
    }
    pub(crate) fn buffer(&self) -> &ValidatedTemplateBuffer {
        &self.1
    }
}
impl From<ValidatedTemplateTimelineElement> for CheckedTemplateTimelineElementMapping {
    fn from(validated: ValidatedTemplateTimelineElement) -> Self {
        Self(validated.0.into(), validated.1.into())
    }
}

impl From<ValidatedTemplateTimelineElement> for TemplateTimelineElement {
    fn from(validated: ValidatedTemplateTimelineElement) -> Self {
        let map = CheckedTemplateTimelineElementMapping::from(validated);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ValidatedTemplateSegment {
    name: String,
    note: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedTemplateSegment {
    pub(crate) fn from_draft(
        draft: &DraftTemplateSegment,
    ) -> Validated<Self, TemplateTimelineElementValidationError> {
        let name = Validated::from(rules::segment_name_exists(draft.name().map(Into::into)));
        let duration = Validated::from(rules::segment_duration_is_valid(draft.duration()));
        Validated::map2(name, duration, |name, duration| Self {
            name,
            note: draft.note().map(|n| n.to_string()),
            duration,
        })
    }

    // ----------------------
    // ゲッター
    // ----------------------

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

impl From<ValidatedTemplateSegment> for CheckedTemplateSegmentMapping {
    fn from(validated: ValidatedTemplateSegment) -> Self {
        Self {
            name: validated.name,
            note: validated.note,
            duration: validated.duration.into(),
        }
    }
}
impl From<ValidatedTemplateSegment> for TemplateSegment {
    fn from(validated: ValidatedTemplateSegment) -> Self {
        let map = CheckedTemplateSegmentMapping::from(validated);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) struct ValidatedTemplateBuffer {
    name: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedTemplateBuffer {
    pub(crate) fn from_draft(
        draft: &DraftTemplateBuffer,
    ) -> Validated<Self, TemplateTimelineElementValidationError> {
        let duration = Validated::from(rules::buffer_duration_is_valid(draft.duration()));

        Validated::map(duration, |duration| Self {
            name: draft.name().map(|n| n.to_string()),
            duration,
        })
    }

    pub(crate) fn duration(&self) -> ValidatedTimeDelta {
        self.duration
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
impl From<ValidatedTemplateBuffer> for CheckedTemplateBufferMapping {
    fn from(validated: ValidatedTemplateBuffer) -> Self {
        Self {
            name: validated.name,
            duration: validated.duration.into(),
        }
    }
}

impl From<ValidatedTemplateBuffer> for TemplateBuffer {
    fn from(validated: ValidatedTemplateBuffer) -> Self {
        let map = CheckedTemplateBufferMapping::from(validated);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTemplateTimelineElementWarning {
    NotNamedSegment,
    InvalidSegmentDuration,
    InvalidBufferDuration,
}
impl From<TemplateTimelineElementValidationError> for DraftTemplateTimelineElementWarning {
    fn from(err: TemplateTimelineElementValidationError) -> Self {
        match err {
            TemplateTimelineElementValidationError::NotNamedSegment => Self::NotNamedSegment,
            TemplateTimelineElementValidationError::InvalidSegmentDuration(_) => {
                Self::InvalidSegmentDuration
            }
            TemplateTimelineElementValidationError::InvalidBufferDuration(_) => {
                Self::InvalidBufferDuration
            }
        }
    }
}

pub(crate) fn warnings_for_timeline_element(
    draft: &DraftTemplateTimelineElement,
) -> Vec<DraftTemplateTimelineElementWarning> {
    let result = ValidatedTemplateTimelineElement::from_draft(draft);
    match result {
        Validated::Good(_) => Vec::new(),
        Validated::Fail(errors) => errors
            .into_iter()
            .map(DraftTemplateTimelineElementWarning::from)
            .collect(),
    }
}
