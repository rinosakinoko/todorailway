use chrono::{NaiveTime, TimeDelta};
use todorailway_types::{
    DraftTemplateScheduleId, TemplateScheduleId, TemplateTrainPathId, TrainType,
};
use validated::Validated::Fail;

use crate::edit_session::{
    DraftTemplateSchedule, DraftTemplateScheduleRestoreMap, DraftTemplateTrainPath,
    TemplateScheduleValidationError, TemplateTrainPath,
    TemplateTrainPathOrSpaceTimeForDraftRestoreMap, ValidatedTemplateSchedule,
    ValidatedTemplateTrainPath,
};

fn start_time() -> NaiveTime {
    NaiveTime::from_hms_opt(10, 0, 0).unwrap()
}

fn minimal_train_path() -> TemplateTrainPath {
    let mut draft =
        DraftTemplateTrainPath::new("test_path_1".to_string(), TrainType::LimitedExpress);

    draft.push_timeline_element(
        "test_elem_1".to_string(),
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    let validated = ValidatedTemplateTrainPath::from_draft(&draft);

    eprintln!("{:?}", validated);
    validated.unwrap().into()
}

#[test]
fn happy_path() {
    // given
    let mut draft = DraftTemplateSchedule::new(start_time(), "test_schedule_1".to_string());

    // train_path同士の間にはspace_timeがあってもなくてもいい。
    draft.push_train_path(minimal_train_path());
    draft.push_space_time(TimeDelta::minutes(60));
    draft.push_train_path(minimal_train_path());
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedTemplateSchedule::from_draft(&draft);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_empty_schedule() {
    // given
    let draft = DraftTemplateSchedule::new(start_time(), "test_schedule_1".to_string());
    // draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedTemplateSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 2);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateScheduleValidationError::EmptySchedule)));

            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateScheduleValidationError::InvalidScheduleDuration(_)
            )));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_minus_train_path_interval() {
    // given
    let mut draft = DraftTemplateSchedule::new(start_time(), "test_schedule_1".to_string());

    draft.push_train_path(minimal_train_path());
    draft.push_space_time(TimeDelta::seconds(-30));
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedTemplateSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateScheduleValidationError::SpaceTimeNotPositive { .. }
            )));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_schedule_duration() {
    // given
    let mut draft = DraftTemplateSchedule::new(start_time(), "test_schedule_1".to_string());

    let long_path: TemplateTrainPath = {
        let mut draft =
            DraftTemplateTrainPath::new("test_path_1".to_string(), TrainType::LimitedExpress);
        draft.push_timeline_element(
            "test_elem_1".to_string(),
            TimeDelta::hours(10),
            TimeDelta::minutes(5),
        );

        ValidatedTemplateTrainPath::from_draft(&draft)
            .unwrap()
            .into()
    };
    draft.push_train_path(long_path.clone());
    draft.push_space_time(TimeDelta::hours(1));
    draft.push_train_path(long_path.clone());
    draft.push_train_path(long_path.clone());
    // when
    let validated = ValidatedTemplateSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors.iter().any(|e| matches!(
                e,
                TemplateScheduleValidationError::InvalidScheduleDuration(_)
            )));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_deleted_train_path() {
    // given
    let draft_restore = DraftTemplateScheduleRestoreMap {
        draft_id: DraftTemplateScheduleId::new_v4(),
        id_source: TemplateScheduleId::new_v4(),
        name: "test_schedule_1".to_string(),
        note: None,
        train_paths: vec![
            TemplateTrainPathOrSpaceTimeForDraftRestoreMap::DeletedTrainPath(
                TemplateTrainPathId::new_v4(),
            ),
        ],
        start_time: start_time(),
    };

    let mut draft = DraftTemplateSchedule::restore(draft_restore).unwrap();

    draft.push_train_path(minimal_train_path());
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedTemplateSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, TemplateScheduleValidationError::TrainPathNotFound { .. })));
        }
        _ => panic!("Expected Fail"),
    }
}
