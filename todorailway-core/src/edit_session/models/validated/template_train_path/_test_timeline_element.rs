use chrono::TimeDelta;
use validated::Validated::Fail;

use crate::edit_session::{
    models::validated::error::TemplateTimelineElementValidationError, DraftTemplateTimelineElement,
    ValidatedTemplateTimelineElement,
};

#[test]
fn happy_path() {
    // given
    let draft = DraftTemplateTimelineElement::new(
        "test_elem_1".to_string(),
        TimeDelta::minutes(10),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTemplateTimelineElement::from_draft(&draft);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_0_duration_segment() {
    // given
    let draft = DraftTemplateTimelineElement::new(
        "test_elem_1".to_string(),
        TimeDelta::zero(),
        TimeDelta::minutes(5),
    );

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
    let draft = DraftTemplateTimelineElement::new(
        "test_elem_1".to_string(),
        TimeDelta::hours(24) + TimeDelta::seconds(1),
        TimeDelta::minutes(5),
    );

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
    let draft = DraftTemplateTimelineElement::new(
        "test_elem_1".to_string(),
        TimeDelta::minutes(10),
        TimeDelta::zero(),
    );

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
    let draft = DraftTemplateTimelineElement::new(
        "test_elem_1".to_string(),
        TimeDelta::minutes(25),
        TimeDelta::hours(24) + TimeDelta::seconds(1),
    );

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
