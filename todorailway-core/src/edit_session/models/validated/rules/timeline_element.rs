pub(crate) mod domain {

    use chrono::TimeDelta;

    use crate::edit_session::models::validated::{
        error::TimelineElementValidationError, time::ValidatedTimeDelta,
    };

    pub(crate) fn segment_duration_is_valid(
        duration: TimeDelta,
    ) -> Result<ValidatedTimeDelta, TimelineElementValidationError> {
        ValidatedTimeDelta::new(duration)
            .map_err(TimelineElementValidationError::InvalidSegmentDuration)
    }

    pub(crate) fn buffer_duration_is_valid(
        duration: TimeDelta,
    ) -> Result<ValidatedTimeDelta, TimelineElementValidationError> {
        ValidatedTimeDelta::new(duration)
            .map_err(TimelineElementValidationError::InvalidBufferDuration)
    }
}

pub(crate) mod template {

    use chrono::TimeDelta;

    use crate::edit_session::models::validated::{
        error::TemplateTimelineElementValidationError, time::ValidatedTimeDelta,
    };

    pub(crate) fn segment_duration_is_valid(
        duration: TimeDelta,
    ) -> Result<ValidatedTimeDelta, TemplateTimelineElementValidationError> {
        ValidatedTimeDelta::new(duration)
            .map_err(TemplateTimelineElementValidationError::InvalidSegmentDuration)
    }

    pub(crate) fn buffer_duration_is_valid(
        duration: TimeDelta,
    ) -> Result<ValidatedTimeDelta, TemplateTimelineElementValidationError> {
        ValidatedTimeDelta::new(duration)
            .map_err(TemplateTimelineElementValidationError::InvalidBufferDuration)
    }
}
