use chrono::{DateTime, Utc};
use todorailway_types::TimelineElementId;

use crate::{models::ValidatedTrainPath, test_fixture::raw::path_2elem_set};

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
    use todorailway_types::TimelineElementId;

    use crate::models::validated::train_path::search_tests::set_up_path;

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
    use todorailway_types::TimelineElementId;

    use crate::models::validated::{
        error::NotFoundInScheduleError, train_path::search_tests::set_up_path, ValidatedModelError,
    };

    #[test]
    fn correctly_works() {
        let (path, elem_ids_vec) = set_up_path();

        for (i, elem_id) in elem_ids_vec.iter().enumerate() {
            let next_elem = path.find_next_timeline_element_based_on_id(*elem_id);

            let is_last_item = i == elem_ids_vec.len() - 1;
            if is_last_item {
                // idに最後の要素が渡された場合は、iteratorのnext()がNoneになる
                assert!(next_elem.unwrap().is_none());
            } else {
                let next_elem_id = elem_ids_vec[i + 1];
                assert!(next_elem.unwrap().is_some_and(|e| *e.id() == next_elem_id));
            }
        }
    }
    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path();

        let invalid_id = TimelineElementId::new(uuid::Uuid::new_v4());

        let result = path.find_next_timeline_element_based_on_id(invalid_id);

        assert!(
            matches!(result, Err(ValidatedModelError::NotFoundInScheduleError(NotFoundInScheduleError

                ::TimelineElement { element_id })) if element_id == invalid_id)
        );
    }
}

#[cfg(test)]
mod find_following_timeline_elements_after_id {
    use todorailway_types::TimelineElementId;

    use crate::models::validated::{
        error::NotFoundInScheduleError, train_path::search_tests::set_up_path, ValidatedModelError,
    };

    #[test]
    fn correctly_works() {
        let (path, elem_ids_vec) = set_up_path();

        for (base_elem_idx, base_elem_id) in elem_ids_vec.iter().enumerate() {
            let following_elems = path.find_following_timeline_elements_after_id(*base_elem_id);

            let expected_following_elems = &elem_ids_vec[base_elem_idx + 1..];

            following_elems
                .unwrap()
                .zip(expected_following_elems)
                .for_each(|(elem, expected)| assert_eq!(elem.id(), expected));
        }
    }

    #[test]
    fn invalid_id_fails() {
        let (path, _) = set_up_path();

        let invalid_id = TimelineElementId::new(uuid::Uuid::new_v4());

        let result = path.find_following_timeline_elements_after_id(invalid_id);

        assert!(
            matches!(result, Err(ValidatedModelError::NotFoundInScheduleError(NotFoundInScheduleError::TimelineElement { element_id })) if element_id == invalid_id)
        );
    }
}
