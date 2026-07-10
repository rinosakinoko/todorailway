use chrono::{DateTime, Duration, TimeZone, Utc};

use crate::dispatch_session::error::BrokenRefError;
use crate::test_fixture::set_up_schedule;
use nonempty_collections::NonEmptyIterator;

use super::schedule::{
    find_following_train_paths_after_id, find_next_train_path_based_on_id, find_task_from_id,
    find_timeline_element_from_id_in_schedule, find_train_path_from_id,
};
use todorailway_types::{TaskId, TimelineElementId, TrainPathId};

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}
fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
    base_time() + Duration::minutes(minutes)
}

#[cfg(test)]
mod find_train_path_from_id {

    use super::*;

    #[test]
    fn correctly_works() {
        let schedule = set_up_schedule(base_time(), 4, 1, 0);
        let path_ids_vec: Vec<_> = schedule.train_paths().map(|p| *p.id()).collect();

        for path_id in path_ids_vec {
            let result = find_train_path_from_id(&schedule, path_id);
            assert!(result.is_some_and(|p| *p.id() == path_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let schedule = set_up_schedule(base_time(), 4, 1, 0);

        let invalid_id = TrainPathId::new_v4();

        let result = find_train_path_from_id(&schedule, invalid_id);

        assert!(result.is_none());
    }
}

#[cfg(test)]
mod find_next_train_path_based_on_id {

    use super::*;

    #[test]
    fn correctly_works() {
        let schedule = set_up_schedule(base_time(), 4, 1, 0);
        let path_ids_vec: Vec<_> = schedule.train_paths().map(|p| *p.id()).collect();

        for (i, path_id) in path_ids_vec.iter().enumerate() {
            let next_path = find_next_train_path_based_on_id(&schedule, *path_id);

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
        let schedule = set_up_schedule(base_time(), 4, 1, 0);

        let invalid_id = TrainPathId::new_v4();

        let result = find_next_train_path_based_on_id(&schedule, invalid_id);

        assert!(
            matches!(result, Err(BrokenRefError::TrainPath { path_id }) if path_id == invalid_id)
        );
    }
}

#[cfg(test)]
mod find_following_train_paths_after_id {

    use super::*;

    #[test]
    fn correctly_works() {
        let schedule = set_up_schedule(base_time(), 4, 1, 0);
        let path_ids_vec: Vec<_> = schedule.train_paths().map(|p| *p.id()).collect();

        for (base_path_idx, base_path_id) in path_ids_vec.iter().enumerate() {
            let following_paths = find_following_train_paths_after_id(&schedule, *base_path_id);

            let expected_following_paths_id_vec = &path_ids_vec[base_path_idx + 1..];

            following_paths
                .unwrap()
                .zip(expected_following_paths_id_vec)
                .for_each(|(path, expected)| assert_eq!(path.id(), expected));
        }
    }

    #[test]
    fn invalid_id_fails() {
        let schedule = set_up_schedule(base_time(), 4, 1, 0);

        let invalid_id = TrainPathId::new_v4();

        let result = find_following_train_paths_after_id(&schedule, invalid_id);

        assert!(
            matches!(result, Err(BrokenRefError::TrainPath { path_id }) if path_id == invalid_id)
        );
    }
}

#[cfg(test)]
mod find_task_from_id {

    use super::*;

    #[test]
    fn correctly_works() {
        let schedule = set_up_schedule(base_time(), 2, 1, 2);
        let task_ids: Vec<_> = schedule.tasks().map(|t| *t.id()).collect();

        for task_id in task_ids {
            let result = find_task_from_id(&schedule, task_id);
            assert!(result.is_some_and(|t| *t.id() == task_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let schedule = set_up_schedule(base_time(), 2, 1, 2);

        let invalid_id = TaskId::new_v4();

        let task = find_task_from_id(&schedule, invalid_id);
        assert!(task.is_none());
    }
}

#[cfg(test)]
mod find_timeline_element_from_id {

    use super::*;

    #[test]
    fn correctly_works() {
        let schedule = set_up_schedule(base_time(), 2, 2, 0);
        let elem_ids: Vec<_> = schedule
            .train_paths()
            .flat_map(|p| p.timeline_elements().map(|t| t.id()))
            .collect();

        for elem_id in elem_ids {
            let element = find_timeline_element_from_id_in_schedule(&schedule, *elem_id);
            assert!(element.is_some_and(|e| *e.id() == *elem_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let schedule = set_up_schedule(base_time(), 2, 2, 0);
        let invalid_id = TimelineElementId::new_v4();

        let element = find_timeline_element_from_id_in_schedule(&schedule, invalid_id);
        assert!(element.is_none());
    }
}
