use chrono::{DateTime, Utc};

use crate::{
    models::{TimelineElementId, ValidatedTrainPath},
    test_fixture::raw::path_2elem_set,
};

fn base_time() -> DateTime<Utc> {
    Utc::now()
}
fn set_up_path() -> (ValidatedTrainPath, Vec<TimelineElementId>) {
    let path = ValidatedTrainPath::try_from(path_2elem_set(base_time())).unwrap();

    let elem_ids: Vec<_> = path.timeline_elements().map(|e| *e.id()).collect();

    (path, elem_ids)
}

#[cfg(test)]
mod find_timeline_element_from_id {
    use crate::models::{validated::train_path::search_tests::set_up_path, TimelineElementId};

    #[test]
    fn correctly_works() {
        let (path, elem_ids_vec) = set_up_path();

        for elem_id in elem_ids_vec {
            let result = path.find_timeline_element_from_id(elem_id);

            assert!(result.is_some_and(|e| *e.id() == elem_id));
        }
    }

    #[test]
    fn invalid_id_returns_none() {
        let (path, _) = set_up_path();

        let invalid_id = TimelineElementId::new(uuid::Uuid::new_v4());

        let result = path.find_timeline_element_from_id(invalid_id);

        assert!(result.is_none());
    }
}

#[cfg(test)]
mod find_next_timeline_element_based_on_id {
    use crate::{
        error::ScheduleError,
        models::{validated::train_path::search_tests::set_up_path, TimelineElementId},
    };

    #[test]
    fn correctly_works() {
        let (path, elem_ids_vec) = set_up_path();

        for (i, elem_id) in elem_ids_vec.iter().enumerate() {
            let result = path.find_next_timeline_element_based_on_id(*elem_id);

            let is_last_item = i == elem_ids_vec.len() - 1;
            if is_last_item {
                // idに最後の要素が渡された場合は、iteratorのnext()がNoneになる
                assert!(result.unwrap().is_none());
            } else {
                let next_elem_id = elem_ids_vec[i + 1];
                assert!(result.unwrap().is_some_and(|e| *e.id() == next_elem_id));
            }
        }
    }
    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path();

        let invalid_id = TimelineElementId::new(uuid::Uuid::new_v4());

        let result = path.find_next_timeline_element_based_on_id(invalid_id);

        assert!(matches!(result, Err(ScheduleError

                ::TimelineElementNotFound { element_id }) if element_id == invalid_id));
    }
}

#[cfg(test)]
mod find_following_timeline_element_after_id {
    use crate::{
        error::ScheduleError,
        models::{validated::train_path::search_tests::set_up_path, TimelineElementId},
    };

    #[test]
    fn correctly_works() {
        let (path, elem_ids_vec) = set_up_path();

        for (base_elem_idx, base_elem_id) in elem_ids_vec.iter().enumerate() {
            let result = path.find_following_timeline_element_after_id(*base_elem_id);

            let is_last_item = base_elem_idx == elem_ids_vec.len() - 1;

            if is_last_item {
                // idに最後の要素が渡された場合は、iteratorのnext()がNoneになる
                assert!(result.unwrap().next().is_none());
                return;
            }

            result
                .unwrap()
                .enumerate()
                .for_each(|(idx_in_following_list, following_elem)| {
                    let following_elem_id = elem_ids_vec[base_elem_idx + 1 + idx_in_following_list];
                    assert!(*following_elem.id() == following_elem_id);
                });
            // [ .., base_elem, folloing_elem1, following_elem2, ...]
            //                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
            //                         following_list
        }
    }

    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path();

        let invalid_id = TimelineElementId::new(uuid::Uuid::new_v4());

        let result = path.find_following_timeline_element_after_id(invalid_id);

        assert!(matches!(result, Err(ScheduleError
                ::TimelineElementNotFound { element_id }) if element_id == invalid_id));
    }
}
