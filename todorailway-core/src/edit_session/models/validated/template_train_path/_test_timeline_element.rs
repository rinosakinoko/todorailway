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
    draft.set_name("test_elem_1".to_string());
    draft.set_segment(TimeDelta::minutes(10));
    draft.set_buffer(TimeDelta::minutes(5));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_not_named_segment() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.set_segment(TimeDelta::minutes(10));
    draft.set_buffer(TimeDelta::minutes(5));

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTimelineElementValidationError::NotNamed)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_0_duration_segment() {
    // given
    let mut draft = DraftTemplateTimelineElement::default();
    draft.set_name("test_elem_1".to_string());
    draft.set_segment(TimeDelta::zero());
    draft.set_buffer(TimeDelta::minutes(5));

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
    draft.set_name("test_elem_1".to_string());
    draft.set_segment(TimeDelta::hours(24) + TimeDelta::seconds(1));
    draft.set_buffer(TimeDelta::minutes(5));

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
    draft.set_name("test_elem_1".to_string());
    draft.set_segment(TimeDelta::minutes(10));
    draft.set_buffer(TimeDelta::zero());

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
    draft.set_name("test_elem_1".to_string());
    draft.set_segment(TimeDelta::minutes(25));
    draft.set_buffer(TimeDelta::hours(24) + TimeDelta::seconds(1));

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
