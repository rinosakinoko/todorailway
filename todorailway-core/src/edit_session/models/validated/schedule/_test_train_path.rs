use crate::edit_session::{
    models::validated::{
        error::TrainPathValidationError, schedule::train_path::ValidatedTrainPath,
    },
    DraftTrainPath,
};
use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use todorailway_types::TrainType;
use validated::Validated::Fail;

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

#[test]
fn happy_path() {
    // given
    let mut draft = DraftTrainPath::new("test_path_1".to_string(), TrainType::LimitedExpress);
    draft.push_timeline_element(
        "test_elem_1".to_string(),
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );
    draft.push_timeline_element(
        "test_elem_2".to_string(),
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    // when
    let validated = ValidatedTrainPath::from_draft(&draft, None, base_time());

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_empty_train_path() {
    // given
    let draft = DraftTrainPath::new("test_path_1".to_string(), TrainType::LimitedExpress);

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
    let mut draft = DraftTrainPath::new("test_path_1".to_string(), TrainType::LimitedExpress);
    draft.push_timeline_element(
        "test_elem_1".to_string(),
        TimeDelta::hours(19),
        TimeDelta::minutes(1),
    );
    draft.push_timeline_element(
        "test_elem_2".to_string(),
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
    let mut draft = DraftTrainPath::new("test_path_1".to_string(), TrainType::LimitedExpress);
    // push two invalid timeline elements
    draft.push_timeline_element(
        "test_elem_1".to_string(),
        TimeDelta::zero(),
        TimeDelta::minutes(5),
    );
    draft.push_timeline_element(
        "test_elem_2".to_string(),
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
