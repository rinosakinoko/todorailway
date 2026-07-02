mod train_path {
    use nonempty::NonEmpty;
    use todorailway_types::TrainType;

    use crate::edit_session::{
        models::validated::{
            error::TrainPathValidationError,
            schedule::domain_rules::timeline_element::{
                inspect_buffer_fields, inspect_segment_fields,
            },
        },
        DraftTimelineElement, ValidatedTemplateTimelineElement,
    };

    fn name_exists(name: Option<String>) -> Result<String, TrainPathValidationError> {
        name.ok_or(TrainPathValidationError::NotNamed)
    }

    fn train_type_exists(
        train_type: Option<TrainType>,
    ) -> Result<TrainType, TrainPathValidationError> {
        train_type.ok_or(TrainPathValidationError::WithoutTrainType)
    }

    fn validate_timeline_elements<'a>(
        timeline_elements: impl Iterator<Item = &'a DraftTimelineElement>,
    ) -> Result<Vec<ValidatedTemplateTimelineElement>, NonEmpty<TrainPathValidationError>> {
        let mut validated_elements = Vec::new();
        for (index, elem) in timeline_elements.enumerate() {
            let (s_res, b_res) = (
                inspect_segment_fields(elem.segment()),
                inspect_buffer_fields(elem.buffer()),
            );
            match (s_res, b_res) {
                (Ok((s_name, s_dur)), Ok(b_dur)) => {}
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

mod timeline_element {

    use nonempty::{nonempty, NonEmpty};

    use crate::edit_session::{
        models::validated::{error::TimelineElementValidationError, time::PositiveTimeDelta},
        DraftBuffer, DraftSegment,
    };

    pub(in super::super) fn inspect_segment_fields(
        draft: &DraftSegment,
    ) -> Result<(String, PositiveTimeDelta), NonEmpty<TimelineElementValidationError>> {
        let name_exists = draft
            .name()
            .map(|n| n.to_string())
            .ok_or(TimelineElementValidationError::NotNamedSegment);

        let duration_is_valid = PositiveTimeDelta::new(draft.duration())
            .map_err(|e| TimelineElementValidationError::InvalidSegmentDuration(e));

        match (name_exists, duration_is_valid) {
            (Ok(name), Ok(duration)) => Ok((name, duration)),
            (name, duration) => {
                let mut errors = Vec::new();
                if let Err(e) = name {
                    errors.push(e);
                }
                if let Err(e) = duration {
                    errors.push(e);
                }
                let errors = NonEmpty::from_vec(errors).unwrap(); //ここは必ず1つ以上のエラーがあるのでunwrapしても安全
                Err(errors)
            }
        }
    }

    pub(in super::super) fn inspect_buffer_fields(
        draft: &DraftBuffer,
    ) -> Result<PositiveTimeDelta, NonEmpty<TimelineElementValidationError>> {
        let duration_is_valid = PositiveTimeDelta::new(draft.duration())
            .map_err(|e| TimelineElementValidationError::InvalidBufferDuration(e));

        match duration_is_valid {
            Ok(duration) => Ok(duration),
            Err(e) => {
                let errors = nonempty![e];
                Err(errors)
            }
        }
    }
}
