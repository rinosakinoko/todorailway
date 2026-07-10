use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use todorailway_types::{TimelineElementId, TrainType};
use validated::Validated::Fail;

use crate::{
    edit_session::{
        models::validated::{error::ScheduleValidationError, schedule::ValidatedSchedule},
        DraftSchedule, DraftTask, DraftTrainPath, DraftTrainPathOrSpaceTime,
    },
    models::checked_mapping::CheckedScheduleMapping,
};

// ==============👇️ヘルパー関数ここから👇️==================

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

fn minimal_train_path(draft: &mut DraftTrainPath) {
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    draft.push_timeline_element();
    draft
        .timeline_elements_mut()
        .for_each(|e| e.segment_mut().set_name("test_elem_1".to_string()));
}
fn n_min_train_path(draft: &mut DraftTrainPath, minutes: i64) {
    draft.set_name("test_path_1".to_string());
    draft.set_train_type(TrainType::LimitedExpress);
    draft.push_timeline_element();
    assert!(draft.timeline_elements().count() == 1);
    let seg_min = minutes - 5;
    assert!(
        seg_min > 0,
        "5分を超過する時間を指定してください。seg_min = minutes - 5 = {seg_min}"
    );
    draft.timeline_elements_mut().last().map(|e| {
        e.set_segment(TimeDelta::minutes(seg_min));
        e.set_buffer(TimeDelta::minutes(minutes - seg_min));
    });
}
fn push_train_path<F>(draft: &mut DraftSchedule, f: F)
where
    F: Fn(&mut DraftTrainPath),
{
    draft.push_train_path();
    let last_path = {
        let DraftTrainPathOrSpaceTime::TrainPath(path) = draft.train_paths_mut().last().unwrap()
        else {
            panic!("Last path is not a train path");
        };
        path
    };
    f(last_path);
}
/// 【⚠️注意⚠️】`nth` は　space timeも含めてカウントします。space timeだった場合はpanicします。
fn seg_ids_in_nth_path(draft: &DraftSchedule, n: usize) -> Vec<TimelineElementId> {
    let path = draft
        .train_paths()
        .nth(n)
        .expect("No train path at index n");
    let DraftTrainPathOrSpaceTime::TrainPath(path) = path else {
        panic!("The {n}th path is not a train path");
    };
    path.timeline_elements().map(|e| e.segment().id()).collect()
}
fn push_task<F>(draft: &mut DraftSchedule, f: F)
where
    F: Fn(&mut DraftTask),
{
    draft.push_task();
    let last_task = draft.tasks_mut().last().unwrap();
    f(last_task);
}
// ==============👆️ヘルパー関数ここまで👆️==================
#[test]
fn happy_path() {
    // given
    let mut draft = DraftSchedule::default();
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(base_time());

    // train_path同士の間にはspace_timeがあってもなくてもいい。
    push_train_path(&mut draft, minimal_train_path);
    draft.push_space_time(TimeDelta::minutes(60));
    push_train_path(&mut draft, minimal_train_path);
    push_train_path(&mut draft, minimal_train_path);

    let (seg_id_1, seg_id_2) = {
        (
            seg_ids_in_nth_path(&draft, 0).pop().unwrap(),
            seg_ids_in_nth_path(&draft, 2).pop().unwrap(),
        )
    };

    push_task(&mut draft, |task_1| {
        task_1.set_title("test_task_1".to_string());
        task_1.set_segment_id(Some(seg_id_1));
    });
    push_task(&mut draft, |task_2| {
        task_2.set_title("test_task_2".to_string());
        task_2.set_segment_id(Some(seg_id_2));
    });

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
    push_train_path(&mut draft, minimal_train_path);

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
    push_train_path(&mut draft, minimal_train_path);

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

    push_train_path(&mut draft, minimal_train_path);
    draft.push_space_time(TimeDelta::seconds(-30));
    push_train_path(&mut draft, minimal_train_path);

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

    push_train_path(&mut draft, |p| {
        minimal_train_path(p);
        // 一番最後のsegmentのdurationを24時間以上にすることで、scheduleのdurationが24時間を超えるようにする
        p.timeline_elements_mut()
            .last()
            .unwrap()
            .segment_mut()
            .set_duration(TimeDelta::hours(24) + TimeDelta::seconds(1));
    });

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

    push_train_path(&mut draft, minimal_train_path);
    draft.push_space_time(TimeDelta::hours(24));
    push_train_path(&mut draft, minimal_train_path);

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
    push_train_path(&mut draft, minimal_train_path);

    push_task(&mut draft, |task| {
        task.set_title("test_task_1".to_string());
        task.set_segment_id(Some(TimelineElementId::new_v4()));
    });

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
    push_train_path(&mut draft, minimal_train_path);

    // 空のtrain_path(=不正)を追加する
    push_train_path(&mut draft, |p| {
        minimal_train_path(p);
        p.remove_timeline_element(0).unwrap();
    });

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

    push_train_path(&mut draft, minimal_train_path);
    draft.push_space_time(TimeDelta::minutes(60));
    push_train_path(&mut draft, minimal_train_path);
    push_train_path(&mut draft, minimal_train_path);

    let (seg_id_1, seg_id_2) = {
        (
            seg_ids_in_nth_path(&draft, 0).pop().unwrap(),
            seg_ids_in_nth_path(&draft, 2).pop().unwrap(),
        )
    };

    push_task(&mut draft, |task_1| {
        // task_1.set_title("test_task_1".to_string());
        task_1.set_segment_id(Some(seg_id_1));
    });
    push_task(&mut draft, |task_2| {
        task_2.set_title("test_task_2".to_string());
        task_2.set_segment_id(Some(seg_id_2));
    });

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
    push_train_path(&mut draft, minimal_train_path); // index = 0
    draft.push_space_time(TimeDelta::minutes(20));
    draft.push_space_time(TimeDelta::minutes(10));
    push_train_path(&mut draft, minimal_train_path); // index = 1
    draft.push_space_time(TimeDelta::minutes(40));
    push_train_path(&mut draft, minimal_train_path); // index = 2
    push_train_path(&mut draft, minimal_train_path); // index = 3
    draft.push_space_time(TimeDelta::minutes(50));

    // when
    let validated: CheckedScheduleMapping = ValidatedSchedule::from_draft(&draft).unwrap().into();

    // then
    assert_eq!(validated.train_paths.iter().len(), 4);
    let mut paths = validated.train_paths.iter();
    assert_eq!(
        paths
            .next()
            .and_then(|p| p.interval_from_previous)
            .map(|d| d.as_time_delta())
            .unwrap(),
        TimeDelta::minutes(10)
    );
    assert_eq!(
        paths
            .next()
            .and_then(|p| p.interval_from_previous)
            .map(|d| d.as_time_delta())
            .unwrap(),
        TimeDelta::minutes(30)
    );
    assert_eq!(
        paths
            .next()
            .and_then(|p| p.interval_from_previous)
            .map(|d| d.as_time_delta())
            .unwrap(),
        TimeDelta::minutes(40)
    );
    assert!(paths
        .next()
        .and_then(|p| p.interval_from_previous)
        .is_none());
    assert!(paths.next().is_none());
}

#[test]
fn cache_calculated_correctly() {
    // given
    let start_time = base_time();
    let mut draft = DraftSchedule::default();
    let path_dur_min = 30;
    draft.set_name("test_schedule_1".to_string());
    draft.set_start_time(start_time);

    draft.push_space_time(TimeDelta::minutes(10));
    push_train_path(&mut draft, |d| n_min_train_path(d, path_dur_min)); // index = 0
    draft.push_space_time(TimeDelta::minutes(20));
    draft.push_space_time(TimeDelta::minutes(10));
    push_train_path(&mut draft, |d| n_min_train_path(d, path_dur_min)); // index = 1
    draft.push_space_time(TimeDelta::minutes(40));
    push_train_path(&mut draft, |d| n_min_train_path(d, path_dur_min)); // index = 2
    push_train_path(&mut draft, |d| n_min_train_path(d, path_dur_min)); // index = 3
    draft.push_space_time(TimeDelta::minutes(50));

    // when
    let validated: CheckedScheduleMapping = ValidatedSchedule::from_draft(&draft).unwrap().into();

    // then
    assert_eq!(validated.train_paths.iter().len(), 4);

    let mut accum_delta = TimeDelta::zero();
    let mut paths = validated.train_paths.iter();

    accum_delta += TimeDelta::minutes(10);
    assert_eq!(
        paths.next().map(|p| p.cached_start_time()).unwrap(),
        start_time + accum_delta
    );

    accum_delta += TimeDelta::minutes(path_dur_min + 20 + 10);
    assert_eq!(
        paths.next().map(|p| p.cached_start_time()).unwrap(),
        start_time + accum_delta
    );

    accum_delta += TimeDelta::minutes(path_dur_min + 40);
    assert_eq!(
        paths.next().map(|p| p.cached_start_time()).unwrap(),
        start_time + accum_delta
    );

    accum_delta += TimeDelta::minutes(path_dur_min);
    assert_eq!(
        paths.next().map(|p| p.cached_start_time()).unwrap(),
        start_time + accum_delta
    );
    assert!(paths
        .next()
        .and_then(|p| p.interval_from_previous)
        .is_none());
    assert!(paths.next().is_none());
}
