use todorailway_types::TimelineElementId;
use validated::Validated;

use super::super::rules::timeline_element::domain as rules;
use crate::{
    edit_session::{
        models::validated::{error::TimelineElementValidationError, time::ValidatedTimeDelta},
        DraftBuffer, DraftSegment, DraftTimelineElement,
    },
    models::{
        checked_mapping::{
            CheckedBufferMapping, CheckedSegmentMapping, CheckedTimelineElementMapping,
        },
        Buffer, Segment, TimelineElement,
    },
};

#[derive(Debug, Clone)]
pub struct ValidatedTimelineElement(ValidatedSegment, ValidatedBuffer);
impl ValidatedTimelineElement {
    pub(crate) fn from_draft(
        draft: &DraftTimelineElement,
    ) -> Validated<Self, TimelineElementValidationError> {
        let seg = ValidatedSegment::from_draft(draft.segment());
        let buf = ValidatedBuffer::from_draft(draft.buffer());
        Validated::map2(seg, buf, Self)
    }

    pub(crate) fn segment(&self) -> &ValidatedSegment {
        &self.0
    }
    pub(crate) fn buffer(&self) -> &ValidatedBuffer {
        &self.1
    }
}

impl From<ValidatedTimelineElement> for CheckedTimelineElementMapping {
    fn from(value: ValidatedTimelineElement) -> Self {
        Self(value.0.into(), value.1.into())
    }
}

impl From<ValidatedTimelineElement> for TimelineElement {
    fn from(value: ValidatedTimelineElement) -> Self {
        let map = CheckedTimelineElementMapping::from(value);
        map.into()
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedSegment {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedSegment {
    pub(crate) fn from_draft(
        draft: &DraftSegment,
    ) -> Validated<Self, TimelineElementValidationError> {
        let name = Validated::from(rules::segment_name_exists(draft.name().map(Into::into)));
        let duration = Validated::from(rules::segment_duration_is_valid(draft.duration()));
        Validated::map2(name, duration, |name, duration| Self {
            id: TimelineElementId::new_v4(),
            name,
            note: draft.note().map(|n| n.to_string()),
            duration,
        })
    }

    // ----------------------
    // ゲッター
    // ----------------------
    pub(crate) fn id(&self) -> &TimelineElementId {
        &self.id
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
impl From<ValidatedSegment> for CheckedSegmentMapping {
    fn from(value: ValidatedSegment) -> Self {
        Self {
            id: value.id,
            name: value.name,
            note: value.note,
            duration: value.duration.into(),
        }
    }
}
impl From<ValidatedSegment> for Segment {
    fn from(value: ValidatedSegment) -> Self {
        let map = CheckedSegmentMapping::from(value);
        map.into()
    }
}

#[derive(Debug, Clone)]
pub struct ValidatedBuffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedBuffer {
    pub(crate) fn from_draft(
        draft: &DraftBuffer,
    ) -> Validated<Self, TimelineElementValidationError> {
        let duration = Validated::from(rules::buffer_duration_is_valid(draft.duration()));

        Validated::map(duration, |duration| Self {
            id: TimelineElementId::new_v4(),
            name: draft.name().map(|n| n.to_string()),
            duration,
        })
    }

    pub(crate) fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub(crate) fn duration(&self) -> ValidatedTimeDelta {
        self.duration
    }

    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}
impl From<ValidatedBuffer> for CheckedBufferMapping {
    fn from(value: ValidatedBuffer) -> Self {
        Self {
            id: value.id,
            name: value.name,
            duration: value.duration.into(),
        }
    }
}
impl From<ValidatedBuffer> for Buffer {
    fn from(value: ValidatedBuffer) -> Self {
        let map = CheckedBufferMapping::from(value);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTimelineElementWarning {
    NotNamedSegment,
    InvalidSegmentDuration,
    InvalidBufferDuration,
}
impl From<TimelineElementValidationError> for DraftTimelineElementWarning {
    fn from(err: TimelineElementValidationError) -> Self {
        match err {
            TimelineElementValidationError::NotNamedSegment => Self::NotNamedSegment,
            TimelineElementValidationError::InvalidSegmentDuration(_) => {
                Self::InvalidSegmentDuration
            }
            TimelineElementValidationError::InvalidBufferDuration(_) => Self::InvalidBufferDuration,
        }
    }
}

pub(crate) fn warnings_for_timeline_element(
    draft: &DraftTimelineElement,
) -> Vec<DraftTimelineElementWarning> {
    let result = ValidatedTimelineElement::from_draft(draft);
    match result {
        Validated::Good(_) => Vec::new(),
        Validated::Fail(errors) => errors
            .into_iter()
            .map(DraftTimelineElementWarning::from)
            .collect(),
    }
}
