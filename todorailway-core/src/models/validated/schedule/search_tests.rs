use chrono::{DateTime, TimeZone, Utc};
use todorailway_types::TrainPathId;

use crate::{
    models::ValidatedSchedule, test_fixture::raw::schedule_2path_each_1elem_set_2tasks_each_seg,
};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

fn set_up_schedule() -> (ValidatedSchedule, Vec<TrainPathId>) {
    let schedule =
        ValidatedSchedule::try_from(schedule_2path_each_1elem_set_2tasks_each_seg(base_time()))
            .unwrap();

    let path_ids: Vec<_> = schedule.train_paths().map(|p| *p.id()).collect();

    (schedule, path_ids)
}

#[cfg(test)]
mod find_train_path_from_id {
    use todorailway_types::TrainPathId;

    use crate::models::validated::schedule::search_tests::set_up_schedule;

    #[test]
    fn correctly_works() {
        let (schedule, path_ids_vec) = set_up_schedule();

        for path_id in path_ids_vec {
            let result = schedule.find_train_path_from_id(path_id);
            assert!(result.is_some_and(|p| *p.id() == path_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let (schedule, _) = set_up_schedule();

        let invalid_id = TrainPathId::new(uuid::Uuid::new_v4());

        let result = schedule.find_train_path_from_id(invalid_id);

        assert!(result.is_none());
    }
}

#[cfg(test)]
mod find_next_train_path_based_on_id {
    use todorailway_types::TrainPathId;

    use crate::models::validated::{
        error::NotFoundInScheduleError, schedule::search_tests::set_up_schedule,
        ValidatedModelError,
    };

    #[test]
    fn correctly_works() {
        let (schedule, path_ids_vec) = set_up_schedule();

        for (i, path_id) in path_ids_vec.iter().enumerate() {
            let next_path = schedule.find_next_train_path_based_on_id(*path_id);

            let is_last_item = i == path_ids_vec.len() - 1;
            if is_last_item {
                // idに最後の要素が渡された場合は、iteratorのnext()がNoneになる
                assert!(next_path.unwrap().is_none());
            } else {
                let next_path_id = path_ids_vec[i + 1];
                assert!(next_path.unwrap().is_some_and(|p| *p.id() == next_path_id));
            }
        }
    }
    #[test]
    fn invalid_id_fails() {
        let (schedule, _) = set_up_schedule();

        let invalid_id = TrainPathId::new(uuid::Uuid::new_v4());

        let result = schedule.find_next_train_path_based_on_id(invalid_id);

        assert!(
            matches!(result, Err(ValidatedModelError::NotFoundInScheduleError(NotFoundInScheduleError::TrainPath { path_id })) if path_id == invalid_id)
        );
    }
}

#[cfg(test)]
mod find_following_train_paths_after_id {
    use todorailway_types::TrainPathId;

    use crate::models::validated::{
        error::NotFoundInScheduleError, schedule::search_tests::set_up_schedule,
        ValidatedModelError,
    };

    #[test]
    fn correctly_works() {
        let (schedule, path_ids_vec) = set_up_schedule();

        for (base_path_idx, base_path_id) in path_ids_vec.iter().enumerate() {
            let following_paths = schedule.find_following_train_paths_after_id(*base_path_id);

            let expected_following_paths_id_vec = &path_ids_vec[base_path_idx + 1..];

            following_paths
                .unwrap()
                .zip(expected_following_paths_id_vec)
                .for_each(|(path, expected)| assert_eq!(path.id(), expected));
        }
    }

    #[test]
    fn invalid_id_fails() {
        let (schedule, _) = set_up_schedule();

        let invalid_id = TrainPathId::new(uuid::Uuid::new_v4());

        let result = schedule.find_following_train_paths_after_id(invalid_id);

        assert!(
            matches!(result, Err(ValidatedModelError::NotFoundInScheduleError(NotFoundInScheduleError::TrainPath { path_id })) if path_id == invalid_id)
        );
    }
}

#[cfg(test)]
mod find_task_from_id {

    use todorailway_types::TaskId;

    use crate::{
        models::{validated::schedule::search_tests::base_time, ValidatedSchedule},
        test_fixture::raw::schedule_2path_each_1elem_set_2tasks_each_seg,
    };

    #[test]
    fn correctly_works() {
        let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
        let task_ids: Vec<_> = raw.tasks.iter().map(|t| t.id).collect();

        let schedule = ValidatedSchedule::try_from(raw.clone()).unwrap();

        for task_id in task_ids {
            let result = schedule.find_task_from_id(task_id);
            assert!(result.is_some_and(|t| *t.id() == task_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let raw = schedule_2path_each_1elem_set_2tasks_each_seg(base_time());
        let schedule = ValidatedSchedule::try_from(raw.clone()).unwrap();

        let invalid_id = TaskId::new(uuid::Uuid::new_v4());

        let task = schedule.find_task_from_id(invalid_id);
        assert!(task.is_none());
    }
}

#[cfg(test)]
mod find_timeline_element_from_id {
    use todorailway_types::TimelineElementId;

    use crate::{
        models::{validated::schedule::search_tests::base_time, ValidatedSchedule},
        test_fixture::raw::schedule_1path_2elem_set,
    };

    #[test]
    fn correctly_works() {
        let raw = schedule_1path_2elem_set(base_time());
        let elem_ids: Vec<_> = raw
            .train_paths
            .iter()
            .flat_map(|p| p.timeline_elements.iter().map(|t| t.id()))
            .collect();

        let schedule = ValidatedSchedule::try_from(raw).unwrap();

        for elem_id in elem_ids {
            let element = schedule.find_timeline_element_from_id(elem_id);
            assert!(element.is_some_and(|e| *e.id() == elem_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let raw = schedule_1path_2elem_set(base_time());
        let schedule = ValidatedSchedule::try_from(raw).unwrap();

        let invalid_id = TimelineElementId::new(uuid::Uuid::new_v4());

        let element = schedule.find_timeline_element_from_id(invalid_id);
        assert!(element.is_none());
    }
}
