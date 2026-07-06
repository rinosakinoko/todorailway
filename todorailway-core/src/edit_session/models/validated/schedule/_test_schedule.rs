use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use todorailway_types::{TimelineElementId, TrainType};
use validated::Validated::Fail;

use crate::edit_session::{
    models::validated::{error::ScheduleValidationError, schedule::ValidatedSchedule},
    DraftSchedule, DraftTask, DraftTrainPath,
};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

fn minimal_train_path() -> DraftTrainPath {
    let mut draft = DraftTrainPath::default();
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    draft.push_timeline_element();
    draft
        .timeline_elements_mut()
        .for_each(|e| e.segment_mut().set_name("test_elem_1".to_string()));
    draft
}

#[test]
fn happy_path() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    let (path1, path2) = (minimal_train_path(), minimal_train_path());
    let (seg_id_1, seg_id_2) = (
        path1.timeline_elements().last().unwrap().segment().id(),
        path2.timeline_elements().last().unwrap().segment().id(),
    );
    // train_path同士の間にはspace_timeがあってもなくてもいい。
    draft.push_train_path(path1);
    draft.push_space_time(TimeDelta::minutes(60));
    draft.push_train_path(path2);
    draft.push_train_path(minimal_train_path());

    let mut task_1 = DraftTask::default();
    task_1.set_title("test_task_1".to_string());
    task_1.set_segment_id(Some(seg_id_1));
    draft.push_task(task_1);

    let mut task_2 = DraftTask::default();
    task_2.set_title("test_task_2".to_string());
    task_2.set_segment_id(Some(seg_id_2));
    draft.push_task(task_2);

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    assert!(validated.is_good());
}

#[test]
fn refuse_not_named() {
    // given
    let mut draft = DraftSchedule::default();
    // draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::NotNamed)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_without_start_time() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    // draft.set_start_time(base_time());
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::WithoutStartTime)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_empty_schedule() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());
    // draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 2);
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::EmptySchedule)));

            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::InvalidScheduleDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_minus_train_path_interval() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    draft.push_train_path(minimal_train_path());
    draft.push_space_time(TimeDelta::seconds(-30));
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::SpaceTimeNotPositive { .. })));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_schedule_duration_without_interval() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    let too_long_train_path = {
        let mut path = minimal_train_path();
        path.timeline_elements_mut()
            .last()
            .unwrap()
            .segment_mut()
            .set_duration(TimeDelta::hours(24) + TimeDelta::seconds(1));
        path
    };
    draft.push_train_path(too_long_train_path);

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            // train_path側からもエラーが出るので、エラー数のカウントはしていない
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::InvalidScheduleDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_schedule_duration_with_interval() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    draft.push_train_path(minimal_train_path());
    draft.push_space_time(TimeDelta::hours(24));
    draft.push_train_path(minimal_train_path());

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::InvalidScheduleDuration(_))));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_segment_id() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());
    draft.push_train_path(minimal_train_path());

    let mut task = DraftTask::default();
    task.set_title("test_task_1".to_string());
    task.set_segment_id(Some(TimelineElementId::new_v4()));
    draft.push_task(task);

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert_eq!(errors.iter().count(), 1);
            assert!(errors
                .iter()
                .any(|e| matches!(e, ScheduleValidationError::TaskHasInvalidSegmentId { .. })));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_train_path() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    // 正常のも混ぜとく
    draft.push_train_path(minimal_train_path());

    // 空のtrain_path(=不正)を追加する
    let mut train_path = minimal_train_path();
    train_path.remove_timeline_element(0).unwrap();
    draft.push_train_path(train_path);

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert!(errors.iter().all(
                |e| matches!(e, ScheduleValidationError::TrainPath { index,.. } if *index == 1)
            ));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn refuse_invalid_task() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    let (path1, path2) = (minimal_train_path(), minimal_train_path());
    let (seg_id_1, seg_id_2) = (
        path1.timeline_elements().last().unwrap().segment().id(),
        path2.timeline_elements().last().unwrap().segment().id(),
    );
    draft.push_train_path(path1);
    draft.push_space_time(TimeDelta::minutes(60));
    draft.push_train_path(path2);
    draft.push_train_path(minimal_train_path());

    let mut task_1 = DraftTask::default();
    // task_1.set_title("test_task_1".to_string());
    task_1.set_segment_id(Some(seg_id_1));
    draft.push_task(task_1);

    let mut task_2 = DraftTask::default();
    task_2.set_title("test_task_2".to_string());
    task_2.set_segment_id(Some(seg_id_2));
    draft.push_task(task_2);

    // when
    let validated = ValidatedSchedule::from_draft(&draft);

    // then
    match validated {
        Fail(errors) => {
            assert!(errors
                .iter()
                .all(|e| matches!(e, ScheduleValidationError::Task { index, .. } if *index == 0)));
        }
        _ => panic!("Expected Fail"),
    }
}

#[test]
fn interval_calculated_correctly() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    draft.push_space_time(TimeDelta::minutes(10));
    draft.push_train_path(minimal_train_path()); // index = 0
    draft.push_space_time(TimeDelta::minutes(20));
    draft.push_space_time(TimeDelta::minutes(10));
    draft.push_train_path(minimal_train_path()); // index = 1
    draft.push_space_time(TimeDelta::minutes(40));
    draft.push_train_path(minimal_train_path()); // index = 2
    draft.push_train_path(minimal_train_path()); // index = 3
    draft.push_space_time(TimeDelta::minutes(50));

    // when
    let validated = ValidatedSchedule::from_draft(&draft).unwrap();

    // then
    assert_eq!(validated.train_paths().count(), 4);
    let mut paths = validated.train_paths();
    assert_eq!(
        paths.next().unwrap().interval_from_previous(),
        TimeDelta::minutes(10)
    );
    assert_eq!(
        paths.next().unwrap().interval_from_previous(),
        TimeDelta::minutes(30)
    );
    assert_eq!(
        paths.next().unwrap().interval_from_previous(),
        TimeDelta::minutes(40)
    );
    assert_eq!(
        paths.next().unwrap().interval_from_previous(),
        TimeDelta::minutes(0)
    );
    assert!(paths.next().is_none());
}
