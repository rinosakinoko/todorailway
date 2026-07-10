use crate::edit_session::{
    models::validated::{
        error::TrainPathValidationError, schedule::train_path::ValidatedTrainPath,
    },
    DraftTrainPath,
};
use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use todorailway_types::TrainType;
use validated::Validated::Fail;

fn push_minimal_elem(
    draft: &mut DraftTrainPath,
    name: &str,
    segment_duration: TimeDelta,
    buffer_duration: TimeDelta,
) {
    draft.push_timeline_element();
    let elem = draft.timeline_elements_mut().last().unwrap();
    elem.set_name(name.to_string());
    elem.set_segment(segment_duration);
    elem.set_buffer(buffer_duration);
}

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

#[test]
fn happy_path() {
    // given
    let mut draft = DraftTrainPath::default();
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
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_not_named() {
    // given
    let mut draft = DraftTrainPath::default();
    // draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    push_minimal_elem(
        &mut draft,
        "test_elem_1",
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::NotNamed)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_without_train_type() {
    // given
    let mut draft = DraftTrainPath::default();
    draft.set_name("test_path_1".to_string());
    // draft.set_train_type(TrainType::LimitedExpress);
    push_minimal_elem(
        &mut draft,
        "test_elem_1",
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::WithoutTrainType)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_empty_train_path() {
    // given
    let mut draft = DraftTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);

    // when
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 2);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::EmptyTrainPath)));
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::InvalidTotalDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_total_duration() {
    // given
    let mut draft = DraftTrainPath::default();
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
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::InvalidTotalDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_timeline_elements() {
    // given
    let mut draft = DraftTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    {
        // push not named element
        draft.push_timeline_element();
        let elem = draft.timeline_elements_mut().last().unwrap();
        elem.set_segment(TimeDelta::minutes(25));
        elem.set_buffer(TimeDelta::minutes(5));
    }
    push_minimal_elem(
        &mut draft,
        "test_elem_2",
        TimeDelta::minutes(-25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    match validated {
        Fail(errors) => {
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::TimelineElement { index, .. } if *index == 0)));
            assert!(errors
                .iter()
                .any(|e| matches!(e, TrainPathValidationError::TimelineElement { index, .. } if *index == 1)));
        }
        _ => panic!("Expected Fail"),
    }
}
