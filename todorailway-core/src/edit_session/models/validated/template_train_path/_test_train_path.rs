use chrono::TimeDelta;
use todorailway_types::TrainType;
use validated::Validated::Fail;

use crate::edit_session::{
    DraftTemplateTrainPath, TemplateTrainPathValidationError, ValidatedTemplateTrainPath,
};

fn push_minimal_elem(
    draft: &mut DraftTemplateTrainPath,
    name: &str,
    segment_duration: TimeDelta,
    buffer_duration: TimeDelta,
) {
    draft.push_timeline_element();
    let elem = draft.timeline_elements_mut().last().unwrap();
    elem.segment_mut().set_name(name.to_string());
    elem.segment_mut().set_duration(segment_duration);
    elem.buffer_mut().set_duration(buffer_duration);
}

#[test]
fn happy_path() {
    // given
    let mut draft = DraftTemplateTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    push_minimal_elem(
        &mut draft,
        "test_elem_1",
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );
    push_minimal_elem(
        &mut draft,
        "test_elem_2",
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_not_named() {
    // given
    let mut draft = DraftTemplateTrainPath::default();
    // draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    push_minimal_elem(
        &mut draft,
        "test_elem_1",
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::NotNamed)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_without_train_type() {
    // given
    let mut draft = DraftTemplateTrainPath::default();
    draft.set_name("test_path_1".to_string());
    // draft.set_train_type(TrainType::LimitedExpress);
    push_minimal_elem(
        &mut draft,
        "test_elem_1",
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::WithoutTrainType)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_empty_train_path() {
    // given
    let mut draft = DraftTemplateTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);

    // when
    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 2);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::EmptyTrainPath)));
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::InvalidTotalDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_total_duration() {
    // given
    let mut draft = DraftTemplateTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    push_minimal_elem(
        &mut draft,
        "test_elem_1",
        TimeDelta::hours(19),
        TimeDelta::minutes(1),
    );
    push_minimal_elem(
        &mut draft,
        "test_elem_2",
        TimeDelta::hours(19),
        TimeDelta::minutes(1),
    );

    // when
    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::InvalidTotalDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_timeline_elements() {
    // given
    let mut draft = DraftTemplateTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    {
        // push not named element
        draft.push_timeline_element();
        let elem = draft.timeline_elements_mut().last().unwrap();
        elem.segment_mut().set_duration(TimeDelta::minutes(25));
        elem.buffer_mut().set_duration(TimeDelta::minutes(5));
    }
    push_minimal_elem(
        &mut draft,
        "test_elem_2",
        TimeDelta::minutes(-25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::TimelineElement { index, .. } if *index == 0)));
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateTrainPathValidationError::TimelineElement { index, .. } if *index == 1)));
        }
        _ => panic!("Expected Fail"),
    }
}
