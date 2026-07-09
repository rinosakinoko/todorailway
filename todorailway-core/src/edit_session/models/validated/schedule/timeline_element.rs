use todorailway_types::TimelineElementId;
use validated::Validated;

use super::super::rules::timeline_element::domain as rules;
use crate::{
    edit_session::{
        models::validated::{error::TimelineElementValidationError, time::ValidatedTimeDelta},
        DraftTimelineElement,
    },
    models::{checked_mapping::CheckedTimelineElementMapping, TimelineElement},
};

#[derive(Debug, Clone)]
pub(crate) struct ValidatedTimelineElement {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    segment: ValidatedTimeDelta,
    buffer: ValidatedTimeDelta,
}
impl ValidatedTimelineElement {
    pub(crate) fn from_draft(
        draft: &DraftTimelineElement,
    ) -> Validated<Self, TimelineElementValidationError> {
        let name = Validated::from(rules::name_exists(draft.name().map(Into::into)));
        let segment = Validated::from(rules::segment_duration_is_valid(draft.segment()));
        let buffer = Validated::from(rules::buffer_duration_is_valid(draft.buffer()));

        Validated::map3(name, segment, buffer, |name, segment, buffer| Self {
            id: TimelineElementId::new_v4(),
            name,
            note: draft.note().map(|n| n.to_string()),
            segment,
            buffer,
        })
    }
}

impl From<ValidatedTimelineElement> for CheckedTimelineElementMapping {
    fn from(value: ValidatedTimelineElement) -> Self {
        Self {
            id: value.id,
            name: value.name,
            note: value.note,
            segment: value.segment.into(),
            buffer: value.buffer.into(),
        }
    }
}

impl From<ValidatedTimelineElement> for TimelineElement {
    fn from(value: ValidatedTimelineElement) -> Self {
        let map = CheckedTimelineElementMapping::from(value);
        map.into()
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum DraftTimelineElementWarning {
    NotNamed,
    InvalidSegmentDuration,
    InvalidBufferDuration,
}
impl From<TimelineElementValidationError> for DraftTimelineElementWarning {
    fn from(err: TimelineElementValidationError) -> Self {
        match err {
            TimelineElementValidationError::NotNamed => Self::NotNamed,
            TimelineElementValidationError::InvalidSegmentDuration(_) => {
                Self::InvalidSegmentDuration
            }
            TimelineElementValidationError::InvalidBufferDuration(_) => Self::InvalidBufferDuration,
        }
    }
}
