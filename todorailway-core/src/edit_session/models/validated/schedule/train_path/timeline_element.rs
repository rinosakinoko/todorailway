use todorailway_types::TimelineElementId;

use crate::edit_session::{
    models::validated::{
        error::TimelineElementValidationError,
        schedule::train_path::timeline_element::domain_rules::{
            inspect_buffer_fields, inspect_segment_fields,
        },
        time::PositiveTimeDelta,
    },
    DraftBuffer, DraftSegment, DraftTimelineElement,
};

#[derive(Debug, Clone)]
pub(crate) struct ValidatedTimelineElement(ValidatedSegment, ValidatedBuffer);
impl ValidatedTimelineElement {
    pub(crate) fn from_draft(
        draft: &DraftTimelineElement,
    ) -> Result<Self, TimelineElementValidationError> {
        let segment = ValidatedSegment::from_draft(draft.segment())?;
        let buffer = ValidatedBuffer::from_draft(draft.buffer())?;
        Ok(Self(segment, buffer))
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
    duration: PositiveTimeDelta,
}
impl ValidatedSegment {
    pub(crate) fn from_draft(draft: &DraftSegment) -> Result<Self, TimelineElementValidationError> {
        let (name, duration) = inspect_segment_fields(draft).map_err(|e| e.head)?;

        Ok(Self {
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
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
        self.duration
    }
}
#[derive(Debug, Clone)]
pub(crate) struct ValidatedBuffer {
    id: TimelineElementId,
    name: Option<String>,
    duration: PositiveTimeDelta,
}
impl ValidatedBuffer {
    pub(crate) fn from_draft(draft: &DraftBuffer) -> Result<Self, TimelineElementValidationError> {
        let duration = inspect_buffer_fields(draft).map_err(|e| e.head)?;

        Ok(Self {
            id: TimelineElementId::new_v4(),
            name: draft.name().map(|n| n.to_string()),
            duration,
        })
    }

    pub(crate) fn id(&self) -> &TimelineElementId {
        &self.id
    }
    pub(crate) fn duration(&self) -> PositiveTimeDelta {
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
    let mut warnings = Vec::new();

    let segment_result = inspect_segment_fields(draft.segment());
    let buffer_result = inspect_buffer_fields(draft.buffer());

    if let Err(segment_errors) = segment_result {
        warnings.extend(segment_errors.into_iter().map(Into::into));
    }
    if let Err(buffer_errors) = buffer_result {
        warnings.extend(buffer_errors.into_iter().map(Into::into));
    }
    warnings
}
