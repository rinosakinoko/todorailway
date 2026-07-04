use todorailway_types::TimelineElementId;
use validated::Validated;

use crate::edit_session::{
    models::validated::{error::TimelineElementValidationError, time::ValidatedTimeDelta},
    DraftBuffer, DraftSegment, DraftTimelineElement,
};

#[derive(Debug, Clone)]
pub(crate) struct ValidatedTimelineElement(ValidatedSegment, ValidatedBuffer);
impl ValidatedTimelineElement {
    pub(crate) fn from_draft(
        draft: &DraftTimelineElement,
    ) -> Validated<Self, TimelineElementValidationError> {
        let seg = ValidatedSegment::from_draft(draft.segment());
        let buf = ValidatedBuffer::from_draft(draft.buffer());
        Validated::map2(seg, buf, |seg, buf| Self(seg, buf))
    }

    pub(crate) fn segment(&self) -> &ValidatedSegment {
        &self.0
    }
    pub(crate) fn buffer(&self) -> &ValidatedBuffer {
        &self.1
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ValidatedSegment {
    id: TimelineElementId,
    name: String,
    note: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedSegment {
    pub(crate) fn from_draft(
        draft: &DraftSegment,
    ) -> Validated<Self, TimelineElementValidationError> {
        let name = Validated::from(timeline_element::segment_name_exists(
            draft.name().map(Into::into),
        ));
        let duration = Validated::from(timeline_element::segment_duration_is_valid(
            draft.duration(),
        ));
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
#[derive(Debug, Clone)]
pub(crate) struct ValidatedBuffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: ValidatedTimeDelta,
}
impl ValidatedBuffer {
    pub(crate) fn from_draft(
        draft: &DraftBuffer,
    ) -> Validated<Self, TimelineElementValidationError> {
        let duration =
            Validated::from(timeline_element::buffer_duration_is_valid(draft.duration()));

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

mod timeline_element {

    use chrono::TimeDelta;

    use crate::edit_session::models::validated::{
        error::TimelineElementValidationError, time::ValidatedTimeDelta,
    };

    pub(super) fn segment_name_exists(
        name: Option<String>,
    ) -> Result<String, TimelineElementValidationError> {
        name.ok_or(TimelineElementValidationError::NotNamedSegment)
    }

    pub(super) fn segment_duration_is_valid(
        duration: TimeDelta,
    ) -> Result<ValidatedTimeDelta, TimelineElementValidationError> {
        ValidatedTimeDelta::new(duration)
            .map_err(|e| TimelineElementValidationError::InvalidSegmentDuration(e))
    }

    pub(super) fn buffer_duration_is_valid(
        duration: TimeDelta,
    ) -> Result<ValidatedTimeDelta, TimelineElementValidationError> {
        ValidatedTimeDelta::new(duration)
            .map_err(|e| TimelineElementValidationError::InvalidBufferDuration(e))
    }
}
