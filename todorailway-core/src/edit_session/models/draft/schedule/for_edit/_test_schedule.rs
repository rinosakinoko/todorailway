use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use todorailway_types::{TaskId, TrainPathId, TrainType};
use uuid::Uuid;

use crate::edit_session::{
    CoreEditError, DraftTemplateTrainPath, TemplateTrainPath, ValidatedTemplateTrainPath,
};

use super::*;

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 1, 1, 0, 0, 0).unwrap()
}

// ============================
// Train path related tests
// ============================

fn push_and_return_path(schedule: &mut DraftSchedule, name: &str) -> DraftTrainPathOrSpaceTime {
    schedule.push_train_path(name.to_string(), TrainType::Local);
    let DraftTrainPathOrSpaceTime::TrainPath(p) = schedule.train_paths_mut().last().unwrap() else {
        panic!("last train path is not a train path")
    };

    DraftTrainPathOrSpaceTime::TrainPath(p.clone())
}
fn push_and_return_space_time(
    schedule: &mut DraftSchedule,
    duration: TimeDelta,
) -> DraftTrainPathOrSpaceTime {
    schedule.push_space_time(duration);

    let DraftTrainPathOrSpaceTime::SpaceTime { id_key, duration } =
        schedule.train_paths_mut().last().unwrap()
    else {
        panic!("last train path is not a space time")
    };
    DraftTrainPathOrSpaceTime::SpaceTime {
        duration: *duration,
        id_key: *id_key,
    }
}

fn template_train_path(name: &str) -> TemplateTrainPath {
    let mut template = DraftTemplateTrainPath::default();
    template.set_name(name.to_string());
    template.set_train_type(TrainType::Local);
    template.push_timeline_element(
        "test".to_string(),
        TimeDelta::minutes(25),
        TimeDelta::minutes(5),
    );

    ValidatedTemplateTrainPath::from_draft(&template)
        .expect("template train path validation error")
        .into()
}

#[test]
fn insert_train_path_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "Train 1");
    push_and_return_path(&mut schedule, "Train 2");
    push_and_return_path(&mut schedule, "Train 3");

    // when
    let result = schedule.insert_train_path(1, "Inserted Train".to_string(), TrainType::Local);

    // then
    assert!(result.is_ok());

    let train_paths = {
        let p = schedule.train_paths().nth(1).unwrap();
        match p {
            DraftTrainPathOrSpaceTime::TrainPath(p) => p,
            DraftTrainPathOrSpaceTime::SpaceTime { .. } => panic!("expected train path"),
        }
    };
    assert_eq!(train_paths.name(), "Inserted Train");
}

#[test]
fn cannot_insert_train_path_with_index_out_of_range() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "Train 1");
    push_and_return_path(&mut schedule, "Train 2");

    // when
    let result = schedule.insert_train_path(3, "Inserted Train".to_string(), TrainType::Local);

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
}

#[test]
fn insert_template_train_path_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "Train 1");
    push_and_return_path(&mut schedule, "Train 2");
    push_and_return_path(&mut schedule, "Train 3");

    // when
    let result =
        schedule.insert_train_path_from_template(1, &template_train_path("Template Train"));

    // then
    assert!(result.is_ok());

    let train_paths = {
        let p = schedule.train_paths().nth(1).unwrap();
        match p {
            DraftTrainPathOrSpaceTime::TrainPath(p) => p,
            DraftTrainPathOrSpaceTime::SpaceTime { .. } => panic!("expected train path"),
        }
    };
    assert_eq!(train_paths.name(), "Template Train");
}

#[test]
fn cannot_insert_template_train_path_with_index_out_of_range() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "Train 1");
    push_and_return_path(&mut schedule, "Train 2");

    // when
    let result =
        schedule.insert_train_path_from_template(3, &template_train_path("Template Train"));

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
}

#[test]
fn insert_space_time_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "Train 1");
    push_and_return_path(&mut schedule, "Train 2");
    push_and_return_path(&mut schedule, "Train 3");

    // when
    let result = schedule.insert_space_time(1, TimeDelta::minutes(10));

    // then
    assert!(result.is_ok());

    let space_delta = {
        let p = schedule.train_paths().nth(1).unwrap();
        match p {
            DraftTrainPathOrSpaceTime::TrainPath(_) => panic!("expected space time"),
            DraftTrainPathOrSpaceTime::SpaceTime { duration, .. } => duration,
        }
    };
    assert!(*space_delta == TimeDelta::minutes(10));
}

#[test]
fn cannot_insert_space_time_with_index_out_of_range() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "Train 1");
    push_and_return_path(&mut schedule, "Train 2");

    // when
    let result = schedule.insert_space_time(3, TimeDelta::minutes(10));

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
}

#[test]
fn remove_train_path_works() {
    // given

    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let delta_1 = TimeDelta::minutes(10);
    let delta_2 = TimeDelta::minutes(25);

    let space_1 = push_and_return_space_time(&mut schedule, delta_1); // 0
    let train_1 = push_and_return_path(&mut schedule, "Train 1"); // 1
    let space_2 = push_and_return_space_time(&mut schedule, delta_2); // 2
    let train_2 = push_and_return_path(&mut schedule, "Train 2"); // 3
    let train_3 = push_and_return_path(&mut schedule, "Train 3"); // 4

    let train_2_id = match &train_2 {
        DraftTrainPathOrSpaceTime::TrainPath(p) => p.train_path_id(),
        _ => panic!("expected train path"),
    };
    // when 1
    let result = schedule.remove_train_path(train_2_id);

    // then 1
    assert!(result.is_ok());
    let expected = [
        space_1.clone(),
        train_1.clone(),
        space_2.clone(),
        train_3.clone(),
    ];
    schedule
        .train_paths()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

#[test]
fn remove_space_time_works() {
    // given

    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let delta_1 = TimeDelta::minutes(10);
    let delta_2 = TimeDelta::minutes(25);

    let space_1 = push_and_return_space_time(&mut schedule, delta_1); // 0
    let train_1 = push_and_return_path(&mut schedule, "Train 1"); // 1
    let space_2 = push_and_return_space_time(&mut schedule, delta_2); // 2
    let train_2 = push_and_return_path(&mut schedule, "Train 2"); // 3
    let train_3 = push_and_return_path(&mut schedule, "Train 3"); // 4

    let space_2_id_key = match &space_2 {
        DraftTrainPathOrSpaceTime::SpaceTime { id_key, .. } => *id_key,
        _ => panic!("expected space time"),
    };
    // when
    let result = schedule.remove_space_time(space_2_id_key);
    // then
    assert!(result.is_ok());
    let expected = [
        space_1.clone(),
        train_1.clone(),
        train_2.clone(),
        train_3.clone(),
    ];
    schedule
        .train_paths()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}
#[test]
fn cannot_remove_train_path_with_invalid_id() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());

    schedule.push_space_time(TimeDelta::minutes(10));
    push_and_return_path(&mut schedule, "Train 1");
    schedule.push_space_time(TimeDelta::minutes(25));
    push_and_return_path(&mut schedule, "Train 2");
    push_and_return_path(&mut schedule, "Train 3");
    // when
    let result = schedule.remove_train_path(TrainPathId::new_v4()); // invalid id

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
}

#[test]
fn cannot_remove_space_time_with_invalid_id() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());

    schedule.push_space_time(TimeDelta::minutes(10));
    push_and_return_path(&mut schedule, "Train 1");
    schedule.push_space_time(TimeDelta::minutes(25));
    push_and_return_path(&mut schedule, "Train 2");
    push_and_return_path(&mut schedule, "Train 3");
    // when
    let result = schedule.remove_space_time(Uuid::new_v4()); // invalid id

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
}
#[test]
fn reorder_backward_train_path_or_space_time_works() {
    // given

    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());

    let delta_1 = TimeDelta::minutes(10);
    let delta_2 = TimeDelta::minutes(25);

    // 0
    let space_1 = push_and_return_space_time(&mut schedule, delta_1);
    // 1
    let train_1 = push_and_return_path(&mut schedule, "Train 1");
    // 2
    let space_2 = push_and_return_space_time(&mut schedule, delta_2);
    // 3
    let train_2 = push_and_return_path(&mut schedule, "Train 2");
    // 4
    let train_3 = push_and_return_path(&mut schedule, "Train 3");
    // 5

    // when
    let result = schedule.reorder_train_path_or_space_time(1, 3);

    // then
    assert!(result.is_ok());
    let expected = [
        space_1.clone(),
        space_2.clone(),
        train_2.clone(),
        train_1.clone(),
        train_3.clone(),
    ];
    schedule
        .train_paths()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

#[test]
fn reorder_forward_train_path_or_space_time_works() {
    // given

    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());

    let delta_1 = TimeDelta::minutes(10);
    let delta_2 = TimeDelta::minutes(25);

    // 0
    let space_1 = push_and_return_space_time(&mut schedule, delta_1);
    // 1
    let train_1 = push_and_return_path(&mut schedule, "Train 1");
    // 2
    let space_2 = push_and_return_space_time(&mut schedule, delta_2);
    // 3
    let train_2 = push_and_return_path(&mut schedule, "Train 2");
    // 4
    let train_3 = push_and_return_path(&mut schedule, "Train 3");
    // 5

    // when
    let result = schedule.reorder_train_path_or_space_time(3, 1);

    // then
    assert!(result.is_ok());
    let expected = [
        space_1.clone(),
        train_2.clone(),
        train_1.clone(),
        space_2.clone(),
        train_3.clone(),
    ];
    schedule
        .train_paths()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

#[test]
fn cannot_reorder_train_path_or_space_time_with_indices_out_of_range() {
    // given

    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());

    let delta_1 = TimeDelta::minutes(10);
    let delta_2 = TimeDelta::minutes(25);

    // 0
    let space_1 = push_and_return_space_time(&mut schedule, delta_1);
    // 1
    let train_1 = push_and_return_path(&mut schedule, "Train 1");
    // 2
    let space_2 = push_and_return_space_time(&mut schedule, delta_2);
    // 3
    let train_2 = push_and_return_path(&mut schedule, "Train 2");
    // 4
    let train_3 = push_and_return_path(&mut schedule, "Train 3");
    // 5

    // when
    let result = schedule.reorder_train_path_or_space_time(1, 5);

    // then
    assert!(result.is_err());
    let expected = [
        space_1.clone(),
        train_1.clone(),
        space_2.clone(),
        train_2.clone(),
        train_3.clone(),
    ];
    schedule
        .train_paths()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

// ============================
// Task related tests
// ============================

fn push_and_return_task(schedule: &mut DraftSchedule, title: &str) -> DraftTask {
    schedule.push_task_default();
    let task = schedule.tasks_mut().last().unwrap();
    task.set_title(title.to_string());
    task.clone()
}

#[test]
fn insert_task_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "task_1");
    push_and_return_task(&mut schedule, "task_2");

    // when
    let result = schedule.insert_task(1, "Inserted Task".to_string(), None);

    // then
    assert!(result.is_ok());

    let task = schedule.tasks().nth(1).unwrap();
    assert_eq!(task.title(), "Inserted Task");
}

#[test]
fn cannot_insert_task_with_index_out_of_range() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    push_and_return_path(&mut schedule, "task_1");
    push_and_return_task(&mut schedule, "task_2");

    // when
    let result = schedule.insert_task_default(3);

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
}

#[test]
fn remove_task_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let task_1 = push_and_return_task(&mut schedule, "task_1");
    let task_2 = push_and_return_task(&mut schedule, "task_2");
    let task_3 = push_and_return_task(&mut schedule, "task_3");

    // when
    let result = schedule.remove_task(task_2.id());

    // then
    assert!(result.is_ok());
    let expected = [task_1, task_3];
    schedule
        .tasks()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

#[test]
fn cannot_remove_task_with_invalid_id() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let task_1 = push_and_return_task(&mut schedule, "task_1");
    let task_2 = push_and_return_task(&mut schedule, "task_2");
    let task_3 = push_and_return_task(&mut schedule, "task_3");

    // when
    let result = schedule.remove_task(TaskId::new_v4()); // invalid id

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
    let expected = [task_1, task_2, task_3];
    schedule
        .tasks()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

#[test]
fn reorder_backward_task_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let task_1 = push_and_return_task(&mut schedule, "task_1");
    let task_2 = push_and_return_task(&mut schedule, "task_2");
    let task_3 = push_and_return_task(&mut schedule, "task_3");
    let task_4 = push_and_return_task(&mut schedule, "task_4");

    // when
    let result = schedule.reorder_task(0, 2);

    // then
    assert!(result.is_ok());
    let expected = [task_2, task_3, task_1, task_4];
    schedule
        .tasks()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}
#[test]
fn reorder_forward_task_works() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let task_1 = push_and_return_task(&mut schedule, "task_1");
    let task_2 = push_and_return_task(&mut schedule, "task_2");
    let task_3 = push_and_return_task(&mut schedule, "task_3");
    let task_4 = push_and_return_task(&mut schedule, "task_4");

    // when
    let result = schedule.reorder_task(2, 0);

    // then
    assert!(result.is_ok());
    let expected = [task_3, task_1, task_2, task_4];
    schedule
        .tasks()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}

#[test]
fn cannot_reorder_task_with_indices_out_of_range() {
    // given
    let mut schedule = DraftSchedule::new(base_time(), "test_schedule".to_string());
    let task_1 = push_and_return_task(&mut schedule, "task_1");
    let task_2 = push_and_return_task(&mut schedule, "task_2");
    let task_3 = push_and_return_task(&mut schedule, "task_3");

    // when
    let result = schedule.reorder_task(0, 3);

    // then
    assert!(matches!(result, Err(CoreEditError::InvalidOperation(_))));
    let expected = [task_1, task_2, task_3];
    schedule
        .tasks()
        .zip(expected)
        .for_each(|(found, expected)| assert_eq!(*found, expected));
}
