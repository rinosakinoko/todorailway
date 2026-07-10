use chrono::{DateTime, Duration, TimeZone, Utc};

use crate::{
    dispatch_session::error::BrokenRefError, models::TrainPath, test_fixture::set_up_schedule,
};
use nonempty_collections::NonEmptyIterator;

use super::train_path::{
    calc_timeline_element_start_time, find_following_timeline_elements_after_id,
    find_next_timeline_element_based_on_id, find_timeline_element_from_id,
};
use todorailway_types::TimelineElementId;

fn base_time() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}
fn base_time_plus_minutes(minutes: i64) -> DateTime<Utc> {
    base_time() + Duration::minutes(minutes)
}

fn set_up_path(elem_num_for_each_path: usize) -> (TrainPath, Vec<TimelineElementId>) {
    let schedule = set_up_schedule(base_time(), 1, elem_num_for_each_path, 0);
    let path = schedule.train_paths().next().0.clone();

    let elem_ids = path
        .timeline_elements()
        .map(|e| *e.id())
        .collect::<Vec<_>>();

    (path, elem_ids)
}

#[cfg(test)]
mod find_timeline_element_from_id {
    use super::*;

    #[test]
    fn correctly_works() {
        let (path, elem_ids) = set_up_path(4);

        for elem_id in elem_ids {
            let result = find_timeline_element_from_id(&path, elem_id);

            assert!(result.is_some_and(|e| *e.id() == elem_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let (path, _) = set_up_path(4);

        let invalid_id = TimelineElementId::new_v4();

        let result = find_timeline_element_from_id(&path, invalid_id);

        assert!(result.is_none());
    }
}

#[cfg(test)]
mod find_next_timeline_element_based_on_id {
    use super::*;

    #[test]
    fn correctly_works() {
        let (path, elem_ids) = set_up_path(4);

        for (i, elem_id) in elem_ids.iter().enumerate() {
            let next_elem = find_next_timeline_element_based_on_id(&path, *elem_id);

            let is_last_item = i == elem_ids.len() - 1;
            if is_last_item {
                // idに最後の要素が渡された場合は、iteratorのnext()がNoneになる
                assert!(next_elem.unwrap().is_none());
            } else {
                let next_elem_id = elem_ids[i + 1];
                assert!(next_elem.unwrap().is_some_and(|e| *e.id() == next_elem_id));
            }
        }
    }
    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path(4);

        let invalid_id = TimelineElementId::new_v4();

        let result = find_next_timeline_element_based_on_id(&path, invalid_id);

        assert!(
            matches!(result, Err(BrokenRefError::TimelineElement { element_id }) if element_id == invalid_id)
        );
    }
}

#[cfg(test)]
mod find_following_timeline_elements_after_id {
    use super::*;

    #[test]
    fn correctly_works() {
        let (path, elem_ids) = set_up_path(4);

        for (base_elem_idx, base_elem_id) in elem_ids.iter().enumerate() {
            let following_elems = find_following_timeline_elements_after_id(&path, *base_elem_id);

            let expected_following_elems = &elem_ids[base_elem_idx + 1..];

            following_elems
                .unwrap()
                .zip(expected_following_elems)
                .for_each(|(elem, expected)| assert_eq!(elem.id(), expected));
        }
    }

    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path(4);

        let invalid_id = TimelineElementId::new_v4();

        let result = find_following_timeline_elements_after_id(&path, invalid_id);

        assert!(
            matches!(result, Err(BrokenRefError::TimelineElement { element_id }) if element_id == invalid_id)
        );
    }
}

mod calc_timeline_element_start_time {
    use super::*;

    #[test]
    fn correctly_works() {
        let (path, _) = set_up_path(4);
        let start_time = path.cached_start_time();

        let mut accum_elems_duration = Duration::zero();

        for elem in path.timeline_elements() {
            let elem_id = *elem.id();

            // when
            let result = calc_timeline_element_start_time(&path, elem_id);

            // then
            assert!(result.is_ok_and(|t| t == start_time + accum_elems_duration));

            accum_elems_duration += elem.segment().as_time_delta() + elem.buffer().as_time_delta();
        }
    }

    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path(4);

        let invalid_id = TimelineElementId::new_v4();

        let result = calc_timeline_element_start_time(&path, invalid_id);
        assert!(result.is_err());
    }
}
