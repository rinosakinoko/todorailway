use chrono::TimeDelta;
use validated::Validated::Fail;

use crate::edit_session::{
    models::validated::error::TemplateTimelineElementValidationError, DraftTemplateTimelineElement,
    ValidatedTemplateTimelineElement,
};

#[test]
fn happy_path() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.segment_mut().set_name("test_elem_1".to_string());
    draft.segment_mut().set_duration(TimeDelta::minutes(10));
    draft.buffer_mut().set_duration(TimeDelta::minutes(5));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_not_named_segment() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.segment_mut().set_duration(TimeDelta::minutes(10));
    draft.buffer_mut().set_duration(TimeDelta::minutes(5));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTimelineElementValidationError::NotNamedSegment)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_0_duration_segment() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.segment_mut().set_name("test_elem_1".to_string());
    draft.segment_mut().set_duration(TimeDelta::zero());
    draft.buffer_mut().set_duration(TimeDelta::minutes(5));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateTimelineElementValidationError::InvalidSegmentDuration(_)
            )));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_too_long_duration_segment() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.segment_mut().set_name("test_elem_1".to_string());
    draft
        .segment_mut()
        .set_duration(TimeDelta::hours(24) + TimeDelta::seconds(1));
    draft.buffer_mut().set_duration(TimeDelta::minutes(5));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateTimelineElementValidationError::InvalidSegmentDuration(_)
            )));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_0_duration_buffer() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.segment_mut().set_name("test_elem_1".to_string());
    draft.segment_mut().set_duration(TimeDelta::minutes(10));
    draft.buffer_mut().set_duration(TimeDelta::zero());

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateTimelineElementValidationError::InvalidBufferDuration(_)
            )));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_too_long_duration_buffer() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.segment_mut().set_name("test_elem_1".to_string());
    draft.segment_mut().set_duration(TimeDelta::minutes(25));
    draft
        .buffer_mut()
        .set_duration(TimeDelta::hours(24) + TimeDelta::seconds(1));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateTimelineElementValidationError::InvalidBufferDuration(_)
            )));
        }
        _ => panic!("Expected Fail"),
    }
}
